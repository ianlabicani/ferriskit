use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Read, Seek, Write};
use std::path::Path;

use laravel::console::Console;
use laravel::time::ToSpan;
use laravel::{Error, task};

use super::git::git;

const FILE: &str = "ferriskit-ship.lock";
const TIMEOUT_SECONDS: u32 = 3600;

/// One ship at a time for all the worktrees of a clone, so they take turns instead of racing to
/// push. The operating system drops the lock with its process, so a killed ship blocks nobody.
pub struct ShipLock {
    _file: File,
    /// Whether another ship went first, during which this checkout may have changed.
    pub waited: bool,
}

impl ShipLock {
    pub async fn acquire(console: &mut Console) -> laravel::Result<Self> {
        let shared = git(
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
            "finding the shared git directory",
        )
        .await?;
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(Path::new(&shared).join(FILE))?;

        let mut seconds = 0;
        loop {
            match file.try_lock() {
                Ok(()) => break,
                Err(TryLockError::Error(error)) => return Err(error.into()),
                Err(TryLockError::WouldBlock) if seconds == TIMEOUT_SECONDS => {
                    return Err(Error::msg(
                        "Another worktree is still shipping, so nothing was checked or pushed. Ship again when it is \
                         done.",
                    ));
                }
                Err(TryLockError::WouldBlock) => {}
            }
            if seconds == 0 {
                let mut holder = String::new();
                file.read_to_string(&mut holder)?;
                console.info(format!("{holder} is shipping. Waiting for it to push."));
            }
            task::sleep(1.seconds()).await;
            seconds += 1;
        }

        file.set_len(0)?;
        file.rewind()?;
        write!(file, "{}", laravel::config().app.base_path.display())?;
        Ok(Self {
            _file: file,
            waited: seconds > 0,
        })
    }
}
