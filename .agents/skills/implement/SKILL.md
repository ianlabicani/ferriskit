---
name: implement
description: 'Implement a piece of work based on a spec or set of GitHub issue tickets, test-first, in small increments each shipped to the trunk with laravel ship.'
disable-model-invocation: true
license: MIT
metadata:
    source: https://github.com/mattpocock/skills/tree/main/skills/engineering/implement
---

Implement the work described by the user in the spec or tickets.

Before new work, fix the open review findings: `gh issue list --label review --state open`. Each is fixed in its own increment, `fix-first` findings before any other, and closed from the commit that fixes it ("Fixes #90").

If the user passes a ticket reference, fetch it with `gh issue view <number> --json title,body,comments` (see `.ai/issue-tracker.md`) and state its title before starting. If the reference is ambiguous, ask.

Before writing code, read every rule file `.ai/rules/index.md` maps to the files you will touch, the feature's own included. If the work needs a new feature, load `new-feature` first.

Work in the session's own worktree, in increments: the smallest working step, with its test, that can reach users or ship switched off (`.ai/rules/branches.md`). When the ticket names a flag, its first increment adds the flag in `src/flags.rs`, off, and every later increment builds behind it and tests it on and off (`.ai/rules/flags.md`).

For each increment, work test-first at the seams agreed in the spec: load `testing-laravel-rust-apps`, write a failing test, then make it pass. A new business rule goes where no caller can skip it, returns its own error variant, and gets a row in the feature's rule file.

While working, run `cargo check` and `cargo nextest run <filter>`. Before committing, run `cargo fmt` and `npm run check:fix`. Fix every failure; never weaken a check to get green.

## Evidence

Work ships on evidence, not on your summary. Collect both for every increment, and put the first in its commit message:

1. **Regression test.** For a change to an invariant and for every bug fix, name the test that proves it. Revert only the production change, run that test, and record that it fails for the expected reason. Restore the change and record that it passes.
2. **`laravel check` passes.** `laravel ship` runs it again before it pushes, and pushes nothing while it is red.

## Ship

Ship each finished increment as `.ai/rules/branches.md` describes. Commit it with a message that says what changed and why, references the ticket ("Refs #41", or "Closes #41" on its last increment), and carries the regression evidence. Then run `laravel ship`: it rebases onto the trunk, runs every check, pushes, and reviews what it pushed in fresh sessions that did not write the code.

Read the review it prints. When it files a `review` issue, fix it in the next increment, before new work. A commit that weakens a check listed in `.ai/rules/enforcement.md` says why in a `Weakens-check:` trailer.
