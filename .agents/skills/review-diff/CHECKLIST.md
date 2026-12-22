# Review checklist

The reviewer's standards beyond what `laravel check` enforces. A row of `.ai/rules/enforcement.md` that names a check is covered by that check; spend review attention on the rest.

- [ ] Each new type is in its place: Actions, Queries, models, policies, and errors in `src/features/{feature}/`, under the feature whose vocabulary it uses; props in `src/http/props`; handlers one module per resource.
- [ ] Each Action describes one use case and receives only the explicit typed values it needs. The acting user is an `Actor`, never read from the request.
- [ ] Handlers coordinate HTTP rather than own workflows: authorize, call one use case, respond.
- [ ] Routes carry no permission middleware. `#[laravel::input]` structs validate and normalize only, including the type and size of every upload, and never decide who owns a record.
- [ ] Invariants hold whoever acts: rules on one model in its hooks, rules on a relationship or several models in the Action, inside its transaction, with the row locks they need. Each returns a named variant of the feature's error.
- [ ] Multi-step writes run in one transaction, and side effects fire after it succeeds.
- [ ] The feature's `.ai/rules/features/{feature}.md` explains any new term or invariant, not just its name.
- [ ] Props and API responses list each exposed field on purpose.
- [ ] Ownership and authorization boundaries are enforced, and a test proves another user cannot reach the record.
- [ ] Every invariant change and bug fix has a test shown failing without the production change.
- [ ] Tests prove what a caller sees and what is stored, grouped by feature with one file per page.
- [ ] A new snapshot was read, not only accepted.
- [ ] A changed screen follows `.ai/rules/design.md` where no check reaches: no needless cards or decoration, no invented data or dead controls, and its empty, loading, error, and long states are handled. A button exists for whatever can be dragged, and what can be reversed offers Undo.
- [ ] No new dependency without the user's approval.
- [ ] A supporting type exists because it clarifies a real responsibility.
