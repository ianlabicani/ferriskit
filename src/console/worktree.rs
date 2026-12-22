//! `worktree`: a checkout of its own for each change, so sessions never touch each other's files.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use laravel::console::{Console, command};
use laravel::db::{self, AssertSqlSafe};
use laravel::process::Process;
use laravel::time::ToSpan;
use laravel::{Error, config::Section};

use super::check::env_file_keys;
use super::git::git;
use crate::config::workflow::Workflow;

/// Inside the main checkout and ignored by git, where Claude Code keeps its own.
const DIRECTORY: &str = ".claude/worktrees";

/// Marks, in a worktree's private git directory, one this command made. Only these are cleared
/// away unasked: another tool may still have a session in its own.
const MARKER: &str = "ferriskit-worktree";

/// How long a worktree with nothing left to ship stays.
const KEEP: Duration = Duration::from_secs(24 * 60 * 60);

/// Settings that decide how a project ships, so every worktree shares them.
const SHARED_SETTINGS: [&str; 3] = ["WORKFLOW_", "SHIP_", "REVIEW_"];

/// Make a worktree ready to build and ship from, or finish setting up one that exists.
#[command("worktree")]
pub async fn worktree(
    /// Names it and its branch after the change, such as orders-export.
    name: String,
    /// Remove it, its branch, and its database, once all of its work is on the trunk.
    #[arg(long)]
    remove: bool,
    workflow: Section<Workflow>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let done: laravel::Result<()> = async {
        let worktrees = Worktrees::find(&workflow.trunk).await?;
        let worktree = worktrees.named(&name)?;
        if remove {
            worktrees.remove(&worktree, console).await?;
            console.success(format!("Removed {name}."));
        } else {
            worktrees.clear_finished(&worktree, console).await?;
            worktrees.make(&worktree).await?;
            worktrees.set_up(&worktree, console).await?;
            console.success(format!("Ready: {}", worktree.path.display()));
            console.info("Work only in that folder, commit there, and ship from there.");
        }
        Ok(())
    }
    .await;

    match done {
        Ok(()) => Ok(0),
        Err(error) => {
            console.error(error.to_string());
            Ok(1)
        }
    }
}

struct Worktrees {
    /// The main checkout.
    root: PathBuf,
    trunk: String,
}

struct Worktree {
    name: String,
    path: PathBuf,
}

impl Worktree {
    async fn git(&self, args: &[&str], doing: &str) -> laravel::Result<String> {
        let path = self.path.to_string_lossy();
        git(&[&["-C", &path], args].concat(), &format!("{doing} of {}", self.name)).await
    }

    async fn git_directory(&self) -> laravel::Result<PathBuf> {
        let args = ["rev-parse", "--absolute-git-dir"];
        Ok(self.git(&args, "finding the git directory").await?.into())
    }

    fn exists(&self) -> bool {
        self.path.join(".git").exists()
    }
}

impl Worktrees {
    async fn find(trunk: &str) -> laravel::Result<Self> {
        let shared = git(
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
            "finding the main checkout",
        )
        .await?;
        git(
            &["fetch", "--quiet", "origin", trunk],
            &format!("fetching origin/{trunk}"),
        )
        .await?;

        Ok(Self {
            root: Path::new(&shared).parent().unwrap_or(Path::new("/")).to_path_buf(),
            trunk: trunk.to_string(),
        })
    }

    /// Lowercase and dashes only, so no two names share a database.
    fn named(&self, name: &str) -> laravel::Result<Worktree> {
        let plain = |each: char| each.is_ascii_lowercase() || each.is_ascii_digit() || each == '-';
        if name.is_empty() || name.len() > 40 || name.starts_with('-') || !name.chars().all(plain) {
            return Err(Error::msg(format!(
                "Name the worktree after the change, in up to 40 lowercase letters, digits, and dashes, such as \
                 orders-export; got \"{name}\"."
            )));
        }

        Ok(Worktree {
            name: name.to_string(),
            path: self.root.join(DIRECTORY).join(name),
        })
    }

    async fn make(&self, worktree: &Worktree) -> laravel::Result<()> {
        if worktree.exists() {
            return Ok(());
        }
        let path = worktree.path.to_string_lossy();
        let start = format!("origin/{}", self.trunk);
        git(
            &[
                "worktree",
                "add",
                "--quiet",
                "--no-track",
                "-b",
                &worktree.name,
                &path,
                &start,
            ],
            &format!("creating the worktree {}", worktree.name),
        )
        .await?;

        fs::write(worktree.git_directory().await?.join(MARKER), "")?;
        Ok(())
    }

    /// Its packages, its `.env`, and a seeded database. The `.env` is there only once all of it is,
    /// so running again finishes a setup that failed, and leaves a finished one's data alone.
    async fn set_up(&self, worktree: &Worktree, console: &mut Console) -> laravel::Result<()> {
        let main = fs::read_to_string(self.root.join(".env")).unwrap_or_default();
        let file = worktree.path.join(".env");
        let written = fs::read_to_string(&file).ok();
        let env = match &written {
            Some(own) => own.clone(),
            None => {
                let example = fs::read_to_string(worktree.path.join(".env.example"))?;
                own_env(&example, &main, &worktree.name)?
            }
        };
        let database = value(&env, "DATABASE_URL").unwrap_or_default();
        if database.is_empty() || Some(database) == value(&main, "DATABASE_URL") {
            return Err(Error::msg(format!(
                "{} names no database of its own, so setting it up would change the main checkout's. Give it another \
                 DATABASE_URL, or delete the file to have one written.",
                file.display()
            )));
        }

        console.info("Setting it up. The first build takes a few minutes.");
        run_in(worktree, &["npm", "install"], database).await?;
        if written.is_some() {
            return run_in(
                worktree,
                &["cargo", "run", "--quiet", "--", "migrate", "--force"],
                database,
            )
            .await;
        }

        fs::write(&file, &env)?;
        let made = async {
            run_in(worktree, &["cargo", "run", "--quiet", "--", "key:generate"], database).await?;
            let seed = ["cargo", "run", "--quiet", "--", "migrate:fresh", "--seed", "--force"];
            run_in(worktree, &seed, database).await
        };
        if let Err(error) = made.await {
            fs::remove_file(&file)?;
            return Err(error);
        }
        Ok(())
    }

    /// Clears away what this command made that has nothing left to ship and has not moved for a day.
    async fn clear_finished(&self, keep: &Worktree, console: &mut Console) -> laravel::Result<()> {
        let Ok(entries) = fs::read_dir(self.root.join(DIRECTORY)) else {
            return Ok(());
        };
        for entry in entries.flatten() {
            let Ok(worktree) = self.named(&entry.file_name().to_string_lossy()) else {
                continue;
            };
            if worktree.name == keep.name || !worktree.exists() || !finished_with(&worktree).await? {
                continue;
            }
            // One that still holds work, or is in use, is left for another day.
            if self.remove(&worktree, console).await.is_ok() {
                console.info(format!("Removed the finished worktree {}.", worktree.name));
            }
        }
        Ok(())
    }

    async fn remove(&self, worktree: &Worktree, console: &mut Console) -> laravel::Result<()> {
        let (name, trunk) = (&worktree.name, &self.trunk);
        if !worktree.exists() {
            return Err(Error::msg(format!("There is no worktree {name} in {DIRECTORY}.")));
        }
        if laravel::config().app.base_path.starts_with(&worktree.path) {
            return Err(Error::msg(format!(
                "This is {name} itself. Remove it from the main checkout."
            )));
        }
        let changes = worktree.git(&["status", "--porcelain"], "reading the changes").await?;
        if !changes.is_empty() {
            return Err(Error::msg(format!("{name} has uncommitted changes, so it was kept.")));
        }
        let range = format!("origin/{trunk}..HEAD");
        let unshipped = worktree
            .git(&["rev-list", "--count", &range], "counting the commits")
            .await?;
        if unshipped != "0" {
            return Err(Error::msg(format!(
                "{name} has commits that are not on {trunk}, so it was kept. Ship them first."
            )));
        }

        let env = fs::read_to_string(worktree.path.join(".env")).unwrap_or_default();
        let branch = worktree
            .git(&["rev-parse", "--abbrev-ref", "HEAD"], "reading the branch")
            .await?;
        let path = worktree.path.to_string_lossy();
        git(&["worktree", "remove", &path], &format!("removing {name}")).await?;
        if branch == *name {
            git(&["branch", "-D", name], &format!("deleting the branch {name}")).await?;
        }
        if let Some(database) = own_database(&env, name)
            && let Err(error) = drop_database(database).await
        {
            console.warn(format!("Its database {database} was left: {error}"));
        }
        Ok(())
    }
}

/// Made here, and unmoved for a day.
async fn finished_with(worktree: &Worktree) -> laravel::Result<bool> {
    let directory = worktree.git_directory().await?;
    let moved = fs::metadata(directory.join("logs/HEAD")).and_then(|log| log.modified());
    let idle = moved.ok().and_then(|moved| moved.elapsed().ok()).unwrap_or_default();

    Ok(directory.join(MARKER).exists() && idle > KEEP)
}

/// Runs without the variables this app loaded from its own `.env`, and with the worktree's database
/// even where the shell names another, because the last of these commands empties it.
async fn run_in(worktree: &Worktree, command: &[&str], database: &str) -> laravel::Result<()> {
    let process = Process::new(command.iter().copied())
        .path(&worktree.path)
        .timeout(30.minutes());
    let result = env_file_keys()
        .iter()
        .fold(process, |process, key| process.remove_env(key))
        .env("DATABASE_URL", database)
        .run()
        .await?;
    if result.successful() {
        return Ok(());
    }

    let output = format!("{}\n{}", result.output(), result.error_output());
    let lines: Vec<&str> = output.trim().lines().collect();
    Err(Error::msg(format!(
        "{}\n`{}` failed. Fix the cause and run `laravel worktree {}` again to finish.",
        lines[lines.len().saturating_sub(20)..].join("\n"),
        command.join(" "),
        worktree.name
    )))
}

/// `.env.example` with the main checkout's database server and shipping settings, and nothing else
/// of its: no key, no mail account.
fn own_env(example: &str, main: &str, name: &str) -> laravel::Result<String> {
    let url = value(main, "DATABASE_URL")
        .or_else(|| value(example, "DATABASE_URL"))
        .unwrap_or_default();
    let (address, options) = url.split_once('?').map_or((url, None), |(url, rest)| (url, Some(rest)));
    let (server, database) = address
        .rsplit_once('/')
        .filter(|(server, database)| server.starts_with("postgres") && !database.is_empty())
        .ok_or_else(|| Error::msg("DATABASE_URL in .env names no Postgres database to put the worktree's beside."))?;
    let database = format!("{database}{}", suffix(name));
    // Postgres would cut it short, and two could then be one.
    if database.len() > 63 {
        return Err(Error::msg(format!(
            "The database name {database} is too long. Choose a shorter one."
        )));
    }
    let options = options.map_or(String::new(), |options| format!("?{options}"));

    let mut settings = vec![("DATABASE_URL", format!("{server}/{database}{options}"))];
    settings.extend(
        main.lines()
            .filter_map(|line| line.split_once('='))
            .filter(|(key, _)| SHARED_SETTINGS.iter().any(|shared| key.starts_with(shared)))
            .map(|(key, value)| (key, value.to_string())),
    );
    let kept = example
        .lines()
        .filter(|line| !settings.iter().any(|(key, _)| line.split('=').next() == Some(key)));
    let own = settings.iter().map(|(key, value)| format!("{key}={value}"));

    Ok(kept.map(str::to_string).chain(own).collect::<Vec<_>>().join("\n") + "\n")
}

fn suffix(name: &str) -> String {
    format!("_worktree_{}", name.replace('-', "_"))
}

/// The database [`own_env`] named for this worktree; any other is somebody's own.
fn own_database<'a>(env: &'a str, name: &str) -> Option<&'a str> {
    let url = value(env, "DATABASE_URL")?;
    let database = url.split('?').next()?.rsplit('/').next()?;
    database.ends_with(&suffix(name)).then_some(database)
}

async fn drop_database(name: &str) -> laravel::Result<()> {
    let quoted = name.replace('"', "\"\"");
    db::default_connection()?
        .query(AssertSqlSafe(format!("DROP DATABASE IF EXISTS \"{quoted}\"")))
        .statement()
        .await?;
    Ok(())
}

fn value<'a>(env: &'a str, key: &str) -> Option<&'a str> {
    env.lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value.trim().trim_matches('"'))
}

#[cfg(test)]
mod tests {
    use super::{own_database, own_env};

    const EXAMPLE: &str = "APP_KEY=\nDATABASE_URL=postgres://postgres@127.0.0.1/laravel\nSHIP_REVIEW=now\n";

    #[test]
    fn a_worktree_gets_the_way_the_project_ships_and_no_secret() {
        let main = "APP_KEY=secret\nDATABASE_URL=postgres://me:pw@db/shop?sslmode=disable\nSHIP_REVIEW=later\n";

        assert_eq!(
            own_env(EXAMPLE, main, "orders-export").unwrap(),
            "APP_KEY=\nDATABASE_URL=postgres://me:pw@db/shop_worktree_orders_export?sslmode=disable\nSHIP_REVIEW=later\n"
        );
    }

    #[test]
    fn a_database_name_postgres_would_cut_short_is_refused() {
        let main = format!("DATABASE_URL=postgres://db/{}\n", "s".repeat(50));

        assert!(own_env(EXAMPLE, &main, "orders").is_err());
        assert!(own_env(EXAMPLE, "DATABASE_URL=sqlite::memory:\n", "orders").is_err());
    }

    #[test]
    fn only_the_database_made_for_it_is_its_own() {
        let own = "DATABASE_URL=postgres://db/shop_worktree_orders\n";

        assert_eq!(own_database(own, "orders"), Some("shop_worktree_orders"));
        assert_eq!(own_database(own, "export"), None);
        assert_eq!(own_database("DATABASE_URL=postgres://db/shop\n", "orders"), None);
    }
}
