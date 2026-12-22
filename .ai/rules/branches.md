---
paths:
    - '**'
---

# The trunk

Every change goes to one branch, the trunk: `WORKFLOW_TRUNK`, `main` by default. There are no pull requests unless someone needs one. Small increments reach the trunk often, each checked before the push, reviewed after it, and deployed once CI is green. `laravel doctor` checks what this relies on: `gh` signed in to a GitHub origin, a review runner (`codex` or `claude`), the trunk as GitHub's default branch, a ruleset that blocks deleting and force-pushing it, and the `review` label. `--fix` sets up what it can, after asking.

## One session, one change, one worktree

Before its first edit, a session that will change the project moves into a worktree of its own, so none touches another's files. Reading, planning, and answering questions need none. Later increments of the same change stay in it; an unrelated change gets a new session. From the main checkout, `laravel worktree <name>`, named after the change (`orders-export`), cuts a branch from the latest trunk and gives it its own packages, `.env`, and seeded database. Then move the session into it (in Claude Code, `EnterWorktree` with its `path`), and build, commit, and ship there. Running the command again finishes a setup that failed.

Making a worktree also clears away finished ones: those the command made, a day after they last moved, with nothing uncommitted or unshipped. `laravel worktree <name> --remove` does it at once, database included, and refuses while work would be lost.

Worktrees of one clone ship in turn: `laravel ship` waits while another is between its rebase and its push, so let it wait. A clone on another machine is not covered; there `ship` rebases and checks once more when someone pushed first.

When the rebase conflicts, run `git pull --rebase origin main`. Keep both changes where both can stand, and run the affected tests. Where they disagree about behaviour, read the other commit's message and ask the user which one wins; never drop another session's work to end a conflict. Regenerate a lock file or generated file instead of merging it by hand.

## Ship each increment

Asking for a change is the request to ship it. Commit one working step at a time in the session's worktree, each with its test, and ship it as soon as its checks are green, without asking the user to look first: they review what is live.

Ask before shipping only when:

- a revert could not undo it: a migration that drops or rewrites data that exists, or a change that sends, charges, or deletes something for real users the moment it deploys;
- the user asked to see it first, or to leave it uncommitted.

When the frontend changed, run `npm run test:browser` first, which `ship` leaves to CI. Then run `laravel ship`: it rebases onto the trunk, runs `laravel check`, pushes, and reviews what it pushed. A red check pushes nothing. From a branch it still pushes to the trunk, never to the branch. It warns about a batch that is too big (`SHIP_BATCH_LINES`), too old (`SHIP_MAX_AGE_HOURS`), or drops something from the schema; ship the next change in smaller steps.

Name the ticket in the commit message ("Refs #41", or "Closes #41" on its last increment), so the review reads the spec and the issue closes itself.

## Keep the trunk deployable

Every push can deploy, so an increment is complete in itself: migrations, code, tests, and frontend together. Migrations expand before they contract (`.ai/rules/migrations.md`). Work that is not ready for users ships switched off, behind a flag (`.ai/rules/flags.md`), rather than waiting on a branch. Never force-push the trunk or rewrite its history.

A check that `.ai/rules/enforcement.md` pairs with a rule is never deleted, thinned, or skipped quietly. `laravel check:weakened <from>..<to>` refuses that, before the push and again in CI, unless a commit carries a `Weakens-check: <file or test name> <reason>` trailer. It counts tests and skip markers, so an emptied test body still relies on the review.

## When the trunk breaks

Fixing it comes before anything else. Revert the commit (`git revert <sha>`), ship that to get back to green, then fix forward in a new increment. There are no hotfix branches.

## After the push

A push is finished when CI is. Follow the run of the pushed commit in the background (`gh run watch <id> --exit-status`), then show the output. A run cancelled by a newer push is replaced by that push's run. When it fails, the session that pushed fixes the trunk, as above. A user's report about production comes before any other work.

## Show the output

The user judges what a change delivers, not how it was built. The reply after each ship leads with one or two sentences saying what is different now, in the user's words, and whether it is live, still deploying, or not deployed because CI has no deploy hook. Then a table with a row for each thing they can check:

| What changed | Where to see it | What you should see | Checked by |
| --- | --- | --- | --- |
| Roles can be renamed | `/settings/roles`, the pencil on a row | The new name, and a "Role renamed" toast | Renamed one in the running app |

"Where to see it" is a production address, or a command or file when there is no page; while the project has no production address, give the path. "Checked by" names what was observed, or says "Not checked". A change with nothing to look at gets one row saying what must still behave the same. End with anything failing, unchecked, or waiting on the user.

## Review findings come first

`laravel review` runs two fresh, read-only sessions that did not write the code: one checks the rules, the other the spec. `ship` files what they find as one GitHub issue labelled `review` and sets the `ferriskit/review` status on the commit. Before new work, fix your open `review` issues, `fix-first` findings before any other, and close each from the commit that fixes it ("Fixes #90"), keeping the ticket's "Refs #41" beside it. `laravel review:audit` fails for a trunk commit nobody reviewed.

To review in GitHub Actions instead, set `SHIP_REVIEW=ci` both in `.env` and as a repository variable, with an `OPENAI_API_KEY` or `ANTHROPIC_API_KEY` secret (`.github/workflows/review.yml`). Set the repository variable `REVIEW_AUDIT=true` to run the audit on every push and daily.

The review sends the diff and the files it reads to the runner's provider. Set `SHIP_REVIEW=later` for a repository whose code may not leave the machine.

## Pull requests

For someone who cannot push to the trunk, and for a team that sets `WORKFLOW_REQUIRE_APPROVAL=true`: `laravel ship --pr` pushes the topic branch and opens or updates its pull request, and `laravel review --pr=<number> --publish` comments the findings on it. Review a fork's pull request locally; CI never gives a fork the review keys.

## Releases

A release is a tag on the trunk, `vMAJOR.MINOR.PATCH`, cut by the maintainer. Nothing needs merging to release: the trunk is always what would ship.
