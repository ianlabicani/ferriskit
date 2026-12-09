---
paths:
    - 'src/features/*/queries.rs'
---

# Queries

The canonical examples are in `src/features/access_control/queries.rs`.

## Own one read per Query

A Query is `{Model}ListQuery` or `{Model}Query` with one `pub async fn handle`, building the read behind one page, list, or response. Search and filters are `Option` parameters, so other callers pass `None` and get every row. Search with `Column::contains`, which escapes `%` and `_`.

## Return models, eager-loaded and paginated

Load the relationships (`with`) and counts (`with_count`) the response needs, and return models, a `Vec`, or a `Paginator`, never shapes for the client. A list behind an index page paginates 25 a page and keeps the query string: `.order_by(..).paginate(25).await?.with_query_string()`.

## Take the actor when the read depends on it

Pass `&Actor` when the Query scopes rows to who is asking. A Query whose result is the same for every actor takes no actor; its handler authorizes first.

## Never write

A Query creates, updates, deletes, attaches, or syncs nothing, and dispatches nothing. **Checked** by `models_are_written_only_through_actions` in `tests/architecture/`.
