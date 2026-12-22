---
name: to-tickets
description: 'Break a plan, spec, or the current conversation into tracer-bullet tickets, each declaring its blocking edges, published as GitHub issues.'
disable-model-invocation: true
license: MIT
metadata:
    source: https://github.com/mattpocock/skills/tree/main/skills/engineering/to-tickets
---

# To Tickets

Break a plan, spec, or conversation into a set of **tickets**: tracer-bullet vertical slices, each declaring the tickets that **block** it.

The issue tracker, its labels, and its commands are described in `.ai/issue-tracker.md`.

## Process

### 1. Gather context

Work from whatever is already in the conversation context. If the user passes a reference (a spec path, an issue number or URL) as an argument, fetch it and read its full body and comments.

### 2. Explore the codebase (optional)

If you have not already explored the codebase, do so to understand the current state of the code. Ticket titles and descriptions should use the vocabulary from `.ai/rules/features/`, and respect ADRs in `docs/adr/`.

Look for opportunities to prefactor the code to make the implementation easier. "Make the change easy, then make the easy change."

### 3. Draft vertical slices

Break the work into **tracer bullet** tickets.

<vertical-slice-rules>

- Each slice cuts a narrow but COMPLETE path through every layer (migration, model and invariants, Action or Query, handler and its input, Inertia page, tests): vertical, NOT a horizontal slice of one layer
- If the work needs a new feature, the first ticket runs `laravel make:feature {Name}` and fills in its rule file
- A completed slice is demoable or verifiable on its own
- A slice users should not see yet names its flag (`src/flags.rs`, `.ai/rules/flags.md`): the first such ticket adds it switched off, and the last switches it on and removes it
- Aim for the fewest cohesive slices that keep each diff focused, reviewable, and within a single fresh context window — typically 2–5 for a feature. Every ticket pays a fixed cold-start, `laravel check`, and `laravel review` cost, so group closely related behaviours on the same resource (for example, create and edit together) into one slice and split further only when a slice would overflow a context window, blur review, or block parallel work
- Any prefactoring should be done first

</vertical-slice-rules>

Give each ticket its **blocking edges**: the other tickets that must complete before it can start. A ticket with no blockers can start immediately.

**Wide refactors are the exception to vertical slicing.** A **wide refactor** is one mechanical change (rename a column, retype a shared symbol) whose **blast radius** fans across the whole codebase, so a single edit breaks thousands of call sites at once and no vertical slice can land green. Don't force it into a tracer bullet; sequence it as **expand–contract**. First expand: add the new form beside the old so nothing breaks. Then migrate the call sites over in batches sized by blast radius (per package, per directory), each batch its own ticket blocked by the expand, keeping CI green batch to batch because the old form still exists. Finally contract: delete the old form once no caller remains, in a ticket blocked by every migrate batch. When even the batches can't stay green alone, keep the new form switched off behind a flag until the last batch lands, so every batch still ships green to the trunk (see `.ai/rules/branches.md`).

### 4. Quiz the user

Present the proposed breakdown as a numbered list. For each ticket, show:

- **Title**: short descriptive name
- **Blocked by**: which other tickets (if any) must complete first
- **What it delivers**: the end-to-end behaviour this ticket makes work

Ask the user:

- Does the granularity feel right? (too coarse / too fine)
- Are the blocking edges correct: does each ticket only depend on tickets that genuinely gate it?
- Should any tickets be merged or split further?

Iterate until the user approves the breakdown. In an unattended run, publish it with every ticket labelled `ready-for-human` instead of `ready-for-agent`, so no ticket is picked up before a person approves it ("When a decision needs a person" in `AGENTS.md`).

### 5. Publish the tickets as GitHub issues

Publish the approved tickets as one GitHub issue per ticket, in dependency order (blockers first) so each ticket's blocking edges can reference real issue numbers. Follow `.ai/issue-tracker.md` for the commands. If the source was an existing issue, make each ticket its sub-issue. Apply the `ready-for-agent` label unless instructed otherwise; the tickets are agent-grabbable by construction.

Work the **frontier**: any ticket whose blockers are all done. For a purely linear chain that means top to bottom.

Do NOT close or modify any parent issue.

<issue-template>

## Parent

A reference to the parent issue on the tracker (if the source was an existing issue, otherwise omit this section).

## What to build

The end-to-end behaviour this ticket makes work, from the user's perspective, not layer-by-layer implementation.

## Acceptance criteria

- [ ] Criterion 1
- [ ] Criterion 2

## Blocked by

- A reference to each blocking ticket, or "None (can start immediately)". Omit this section when blockers were set as native edges.

</issue-template>

Avoid specific file paths or code snippets: they go stale fast. Exception: if a prototype produced a snippet that encodes a decision more precisely than prose can (state machine, reducer, schema, type shape), inline it and note briefly that it came from a prototype. Trim to the decision-rich parts, not a working demo, just the important bits.
