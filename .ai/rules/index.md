# Project rules index

Before planning or editing, find the rows whose globs match the file's path and read those rule files. Laravel Rust's own conventions are in `.agents/skills/`; these rules are FerrisKit's layer on top.

| Applies to | Rule file |
| --- | --- |
| `src/features/*/actions.rs`, `src/features/*/queries.rs` | `.ai/rules/actions.md` |
| `tests/**`, `.ai/**` | `.ai/rules/enforcement.md` |
| `src/http/props/**`, `src/http/handlers/**`, `src/http/middleware/handle_inertia_requests.rs` | `.ai/rules/props.md` |
| `resources/js/**`, `vite.config.ts`, `scripts/**` | `.ai/rules/js.md` |
