---
paths:
    - 'resources/js/**'
    - 'vite.config.ts'
    - 'scripts/**'
---

# Frontend

## Build screens from shadcn/ui primitives

Every control and data display comes from the primitives in `resources/js/components/ui` (configured by `components.json`): `Button`, `Input`, `Label`, `Select`, `Checkbox`, `Table`, `Dialog`, and the rest. Never hand-build a `<button>`, `<input>`, `<label>`, `<select>`, `<textarea>`, `<table>`, or `<dialog>` outside `components/ui`.

- When a primitive is missing, add it with the shadcn CLI (`npx shadcn@latest add textarea`) and commit the file it creates. Never write a look-alike by hand.
- Adapt a primitive through its variants (`variant="ghost"`, `size="icon"`) and `className`, which `cn()` merges over its defaults. Change `components/ui` itself only for a change the whole app should share.

**Checked** by oxlint's `react/forbid-elements` in `vite.config.ts` (`npm run check`), which names the primitive to use.

## Keep files short by splitting them as they grow

A page stays at or under 200 lines and any other frontend file at or under 400 (blank lines and comments not counted); `components/ui` is exempt. Split before you reach the limit: move each section, dialog, table, or form into the feature's `partials/` folder, and the page's state into a `use-{feature}.ts` hook beside it. **Checked** by oxlint's `max-lines` in `vite.config.ts`.

## Import payload types generated from Rust

Every server-provided prop type is generated from its Rust struct (see `.ai/rules/props.md`) into `resources/js/types/generated.ts`. A page types its props as `{Page}Props` from `@/types/generated`; shared props are typed on `usePage().props` through `resources/js/types/global.d.ts`. Never hand-write a props interface, and never edit `generated.ts`: change the struct and run `laravel types:generate`. Hand-written files in `resources/js/types` hold only client-side types.

## Link to routes through the generated helpers

Link and submit with the helpers `laravel routes:generate` writes to `resources/js/routes/{module}.ts`, one export per handler: `import { update } from '@/routes/roles'` then `<Link href={update({ role: role.id })}>` or `form.submit(update({ role: role.id }))`. Never hard-code a URL to the app's own routes. Run `laravel routes:generate` after changing a route; `route_helpers_are_up_to_date` in `tests/generated.rs` fails when you forget.

## Test frontend logic with Node's runner

Logic in `resources/js/lib` has a `{name}.test.ts` beside it, run by `node --test` (`npm test`, the `frontend-tests` step of `laravel check`). Await each top-level `test(..)`. Import the module under test with its `.ts` extension.

## Gate controls on server abilities

Show a control only when its ability is true: `can.create`, `can.update`, `auth.can.viewRoles`. Never derive access from roles or permission names in the browser; the server sends what it decided. **Checked** by `permissionNames` in `scripts/frontend-rules.mjs`.

## Save stays disabled until the form changes

Every edit form disables its submit button until `isDirty` (`<Form>`'s render prop or `useForm().isDirty`) and while `processing`. A form that stays on screen after saving sets `setDefaultsOnSuccess`, or Save stays enabled. **Checked** by `submitsUnchanged` in `scripts/frontend-rules.mjs`: a file with a `useForm`, or a `<Form>` with a `defaultValue`, must read `isDirty`.

## Ask before unsaved changes are lost

A form that tracks `isDirty` renders `<UnsavedChanges when={isDirty && !processing} />` inside it, which asks before a link, a refresh, or closing the tab discards the changes. In a dialog, give the `Dialog` `onOpenChange` and `UnsavedChanges` `track`, both from `useUnsavedChanges(setOpen)`. The browser's Back button is not covered: Inertia has no event to stop it. **Checked** by `losesChanges`.

## Pick files with `FileDropzone`

`FileDropzone` adds drag and drop, paste, previews, and refusals a person can read; never use a bare `<Input type="file">`. The server still validates the file. **Checked** by `bareFileInputs`.

## Reuse the list components

A list page is `ListToolbar` (debounced search, extra filters as children), a table partial, and `ListPagination`. Create, rename, and delete use `NameDialog` and `DeleteDialog` from `components/`.

## Let `app.tsx` pick the layout

The app shell is the Laravel React starter kit's: `layouts/app-layout.tsx` (inset sidebar, breadcrumbs, user menu, theme toggle), and `layouts/settings-layout.tsx` inside it for every `Settings/*` page. The `layout` resolver in `resources/js/app.tsx` applies them by component name, so a page never wraps itself in a layout. It sets its title with `<Head title>` and its breadcrumbs with `Page.layout = { breadcrumbs: [...] }`, or a function of its props when a crumb names a record (`Settings/Roles/Permissions.tsx`). A new settings page goes under `Settings/` and gets a link in the Settings nav. The main sidebar's links are `mainNavItems` in `components/app-sidebar.tsx`.

## Name pages after their component path

`pages/{Section}/{Resource}/{Page}.tsx` in PascalCase matches the name the handler renders (`"Settings/Roles/Index"`); a page's own pieces go in `partials/` beside it in kebab case. `assert_inertia().component(..)` fails when the file is missing.
