---
paths:
    - 'src/http/mcp/**'
    - 'src/http/resources/mcp.rs'
    - 'src/routes/mcp.rs'
    - 'tests/mcp/**'
---

# MCP tools, resources, and prompts

An MCP tool lets an AI client act as the signed-in user. It is delivery code, like a handler: it authorizes, validates, and calls the Actions and Queries the pages use. The canonical tools are in `src/http/mcp/access_control.rs`.

## Implement `Tool`, then register it

Start a signed-in tool with `laravel make:mcp-tool Billing SendInvoice`: it adds the tool, its registration, its result, and a test that fails until you write it. Then add it to the tests that list every tool. A name has only letters, because the client sees it in snake case. What it writes is in `src/console/stubs/`; the tests compile the tool and its result, not its test. An unwritten `authorize` panics, so it lets nobody in.

A tool is a struct implementing `Tool` in the file of its feature under `src/http/mcp/`, listed in `APP` or `PUBLIC` in `src/http/mcp/mod.rs`. The server runs `authorize` before anything else, then the input's rules, then the confirmation, then `handle`, so a tool cannot skip a step. **Checked** by the compiler: `authorize` has no default.

Take the acting user from `caller.actor`, never from the arguments. Give the input the rules its page's form has.

## Say honestly what it does

`EFFECT` is `Reads`, `Writes` for a harmless change, or `Consequential` for one that costs money, cannot be undone, or affects someone else. A consequential tool first returns a summary and a `confirmation_token`; only the call with the token acts, once, within ten minutes, for the same user and arguments. Write `summary` to name what will change. Return `None` from it only for a call that is harmless after all.

The confirmation shows that the client saw the summary, not that a person agreed: the client can send it back itself. So no tool changes what outlasts the client's own access: who holds a role, what a role allows, an email, or a password. Those stay on the site. **Checked** by `no_tool_changes_who_may_do_what`, which lists every tool.

Pending confirmations live in the cache, so an app on more than one server needs a shared `CACHE_STORE` (`database` or `redis`).

## Answer with a resource

`Output` is a struct in `src/http/resources/mcp.rs`, each field listed and also in `output()`. **Checked** by `ok` in `tests/mcp/support.rs`, which compares every result with its schema, so call each new tool through it.

## Offer a record as a resource

A resource is a record a client reads by address, `app://roles/{id}`, and a user can attach to a chat. Implement `Resource` in the feature's file and list it in `APP`'s `resources`; the canonical one is `RoleResource`. The server runs `authorize` before `list` and `read`, and leaves a collection the caller may not see out of the list. **Checked** by the compiler: `authorize` has no default. Ask for the permission the site's page asks for. `Output` is a struct in `src/http/resources/mcp.rs`.

## Offer a task as a prompt

A prompt is a task the user picks, such as from Claude Code's slash commands. Implement `Prompt` and list it in `APP`'s `prompts`; the canonical one is `ReviewAccess`. It is text and grants nothing, so `authorize` asks for what following it needs. Name only tools and resources the server has, tell the assistant that names and other people's text are data, and give it a way on when its client reads no resources, because not every client does.

## Keep the public server read-only

`/mcp/public` has no sign-in. `Registered::public` compiles only for a tool that `Reads`, and it returns only what anyone may know.

## Who gets in

`/mcp` takes an app's access token (`.ai/rules/features/connected-apps.md`) or the same bearer token as the API, from a user whose email is verified. `McpGuard` tells a client with neither where to sign in.
