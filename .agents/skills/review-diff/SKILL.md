---
name: review-diff
description: 'Review a range of commits along two axes: Standards (does the code follow this repo''s .ai rules?) and Spec (does it match the originating issue?), and report findings with a severity. Runs both reviews in parallel sub-agents. Use when the user wants to review recent commits, work in progress, or asks to "review since X"; `laravel ship` reviews every push.'
license: MIT
metadata:
    source: https://github.com/mattpocock/skills/tree/main/skills/engineering/code-review
---

Two-axis review of a range of commits, `<from>..<to>`:

- **Standards**: does the code conform to this repo's documented coding standards?
- **Spec**: does the code faithfully implement the originating issue / spec?

Both axes run as **parallel sub-agents** so they don't pollute each other's context, then this skill aggregates their findings.

## What the review is for

The review is feedback, not a gate. It runs after the commits reach the trunk, never holds up integration, and never approves anything: the tests and `laravel check` prove correctness. It is for:

- keeping the code consistent with the project's rules and vocabulary (Standards);
- checking that the change does what its ticket or spec says (Spec);
- catching a check, test, or guidance that was weakened or removed, which nothing else catches without pull requests;
- passing on what the next person to touch this code should know.

Every finding is fixed forward, in the next small increment.

The issue tracker is described in `.ai/issue-tracker.md`. `laravel review` runs both axes without this skill, in fresh sessions of the configured runner, and can publish the findings; use this skill to review within a session.

## Process

### 1. Pin the range

Whatever the user said is the range (`1a2b3c4..5d6e7f8`, `HEAD~5..HEAD`, "since X"). If they gave none, review the unpushed commits, `origin/<trunk>..HEAD`, with the trunk from `WORKFLOW_TRUNK` (`main` by default).

Capture the diff command once: `git diff <from> <to>`. Also note the commits and their messages via `git log <from>..<to> --format='%h %s%n%n%b'`.

Before going further, confirm both ends resolve (`git rev-parse <from> <to>`) and the diff is non-empty. A bad ref or empty diff should fail here, not inside two parallel sub-agents.

### 2. Identify the spec source

Look for the originating spec, in this order:

1. Issue references in the commit messages (`Refs #123`, `Closes #45`), fetched via the workflow in the tracker doc.
2. A path the user passed as an argument.
3. A spec file under `docs/` matching the feature.
4. If nothing is found, ask the user where the spec is. If they say there isn't one, or no user is present (as in an unattended run), the **Spec** sub-agent will skip and report "no spec available".

### 3. Identify the standards sources

The standards for this repo are, always:

- `AGENTS.md`, and the reviewer's [CHECKLIST.md](CHECKLIST.md);
- every rule file `.ai/rules/index.md` maps to a glob that matches a file in the diff: those in `.ai/rules` and the feature rule files in `.ai/rules/features/`.

Skip anything `laravel check` already enforces (rustfmt, Clippy, `vp check`, and every row of `.ai/rules/enforcement.md` that names a check). Review the rows that name nothing: those are the rules only a reviewer catches.

On top of whatever the repo documents, the Standards axis always carries the **smell baseline** below: a fixed set of Fowler code smells (_Refactoring_, ch.3) that applies even when a repo documents nothing. Two rules bind it:

- **The repo overrides.** A documented repo standard always wins; where it endorses something the baseline would flag, suppress the smell.
- **Always a judgement call.** Each smell is a labelled heuristic ("possible Feature Envy"), never a hard violation. Like any standard here, skip anything tooling already enforces.

Each smell reads _what it is_ → _how to fix_; match it against the diff:

- **Mysterious Name**: a function, variable, or type whose name doesn't reveal what it does or holds. → rename it; if no honest name comes, the design's murky.
- **Duplicated Code**: the same logic shape appears in more than one hunk or file in the change. → extract the shared shape, call it from both.
- **Feature Envy**: a method that reaches into another type's data more than its own. → move the method onto the data it envies.
- **Data Clumps**: the same few fields or params keep travelling together (a type wanting to be born). → bundle them into one type, pass that.
- **Primitive Obsession**: a primitive or string standing in for a domain concept that deserves its own type. → give the concept its own small type.
- **Repeated Switches**: the same `match` or `if` cascade on the same type recurs across the change. → put the `match` in one method on the enum, and call it from both.
- **Shotgun Surgery**: one logical change forces scattered edits across many files in the diff. → gather what changes together into one module.
- **Divergent Change**: one file or module is edited for several unrelated reasons. → split so each module changes for one reason.
- **Speculative Generality**: abstraction, parameters, or hooks added for needs the spec doesn't have. → delete it; inline back until a real need shows.
- **Message Chains**: long `a.b().c().d()` navigation the caller shouldn't depend on. → hide the walk behind one method on the first object.
- **Middle Man**: a type or function that mostly just delegates onward. An Action or Query a handler calls is not one: `AGENTS.md` says why. → cut it, call the real target direct.
- **Refused Bequest**: a trait implementation that stubs out or panics on most of what the trait asks. → split the trait, or implement a smaller one.

### 4. Spawn both sub-agents in parallel

Issue both sub-agent calls together, in the foreground, and aggregate the reports they return. Spawn the `standards-reviewer` and `spec-reviewer` agents by name: their definitions pin opus at low effort and carry each reviewer's brief. For a large diff (over about 800 changed lines in `git diff --shortstat <from> <to>`), pass `effort: medium`. Where a client has no agent definitions, pass the model and effort explicitly, as AGENTS.md says, and paste the body of `.claude/agents/standards-reviewer.md` or `spec-reviewer.md` into the prompt as the brief. A user or project instruction about models wins.

**Standards sub-agent prompt** should include:

- The full diff command and commit list.
- The list of standards-source files you found in step 3, **plus the smell baseline from step 3** pasted in full (the sub-agent has no other access to it).

**Spec sub-agent prompt** should include:

- The diff command and commit list.
- The path or fetched contents of the spec.

If the spec is missing, skip the Spec sub-agent and note this in the final report.

### 5. Aggregate

Present the two reports under `## Standards` and `## Spec` headings, verbatim or lightly cleaned. Do **not** merge or rerank findings, because the two axes are deliberately separate (see _Why two axes_).

End with a one-line summary: total findings per axis, and the worst issue _within each axis_ (if any). Don't pick a single winner across axes: that's the reranking the separation exists to prevent.

### 6. Findings

Close the report with a `## Findings` section that lists every finding from both axes, each on one line naming its file, with a severity:

- **fix-first:** a weakened, skipped, or removed check, test, or guidance; a broken invariant; or an invariant change or bug fix with no regression test shown failing without the production change. The next increment fixes or reverts it before anything else.
- **fix-next:** anything else that should change.
- **note:** a remark that needs no change.

Then say whether this session wrote any of the commits. If it did, the report is a self-review and cannot serve as the independent one.

An empty `## Findings` section means nothing to change; say so in one line.

## Why two axes

A change can pass one axis and fail the other:

- Code that follows every standard but implements the wrong thing → **Standards pass, Spec fail.**
- Code that does exactly what the issue asked but breaks the project's conventions → **Spec pass, Standards fail.**

Reporting them separately stops one axis from masking the other.
