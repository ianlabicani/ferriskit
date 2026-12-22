---
paths:
    - 'resources/js/**'
    - 'resources/css/**'
---

# Design

How a screen looks and behaves. The `js` rule covers which components to build it from.

## Pick a direction before building a public page

Generated interfaces look alike because a model without a direction falls back to the average of what it has seen. Banning one cliché only moves it to the next, so start from something specific:

1. Name the product, who uses the page, and the one thing they came to do.
2. Take one reference: a page already in this app, the project's brand, or a product the user names. Follow it closely instead of averaging several. With no brand or reference for a new public page, ask the user for one.
3. Put the brand into the tokens of `resources/css/app.css` (colours, `--radius`, `--font-sans`), each with a light and a dark value, so every page follows it.
4. Build with the real content, then do a separate pass that only removes: anything the page works without goes.

An internal page, such as a list or a settings form, needs no direction of its own. It follows the pages beside it.

## Take out what a page does not need

Each of these is a default someone reaches for without a reason. Keep one only when you can say what it does for this page:

- **A card around everything.** Take away its border, background, and shadow: if nothing is lost, it was not a card. Never put a card in a card; group with space, a heading, or one line.
- **The template landing page:** a centred hero with a pill above the headline and two buttons, then three equal cards of icon, title, and sentence. Let the content decide the layout, and show the product.
- **Decoration that pretends to be information:** status dots that never change, badges on everything, made-up numbers, charts, testimonials, or logos. Show real data or leave the space out.
- **Purple or indigo gradients, glows, glass blur, gradient text,** one recoloured word in a headline, small uppercase labels above every heading, a coloured stripe down the side of a box.
- **Emoji as icons, and sparkles for anything automatic.** Use a `lucide-react` icon that names the thing.
- **Motion for its own sake:** elements that fade in on scroll, bounce, or follow the pointer. Motion shows a change of state or where something went.

## Colour comes from the theme

Use the tokens: `text-muted-foreground`, `bg-muted`, `text-success`, `text-destructive`, `border-destructive/20`. `text-destructive` is for errors on the page, and `text-destructive-foreground` only for text on `bg-destructive`. A named Tailwind colour (`text-green-600`) or one written in place (`bg-[#6366f1]`) misses dark mode and a rebrand. A new meaning gets a new token in `:root` and `.dark`, and in `@theme`. Colour never carries a meaning alone: pair it with words or an icon.

`npm test` fails on a colour outside the theme, on gradient text, and on `transition-all` (`scripts/frontend-rules.mjs`). It also reads the theme itself: text needs 4.5:1 against what it sits on and a focus ring 3:1, in both themes. A token may name a brand colour, as in `--primary: var(--color-brand)`. When it fails, change the token's lightness, not the test. A file that needs a fixed colour, such as a QR code, goes in `THEME_EXCEPTIONS` there with the reason.

## Fields and errors

Wrap each labelled text control in `FormField` (`@/components/form-field`), which ties the label, hint, and error to it:

```tsx
<FormField name="email" label="Email" error={errors.email}>
    {(control) => <Input {...control} type="email" autoComplete="email" />}
</FormField>
```

- A failed submit moves focus to the first invalid field (`focusFirstErrorAfterSubmit`), so a form never does it itself. A control that is not in a `FormField`, such as a code input, sets `aria-invalid` and `aria-describedby`; `npm test` fails on a named text control without them.
- An error says what to do, in the label's words: "Enter your email address", not "Invalid input". Keep what the user typed.
- A placeholder is an example, never the label or a rule the user must remember; that is a `hint`.
- Set `type`, `autoComplete`, and `inputMode`, and `spellCheck={false}` on emails and codes. Never block paste.
- Leave the tab order to the page: no `tabIndex` above 0.

## Every state of a screen

Design the empty, loading, error, and very long version of a screen along with the full one:

- **Empty:** say what would be here and offer the way to add the first one, when the user may. A filter that hides everything says so.
- **Loading:** the button keeps its place and says what is happening ("Saving…"). A skeleton has the shape of what replaces it.
- **Long:** names wrap or truncate without breaking the row; a flex child that truncates needs `min-w-0`.
- **Destructive:** confirm what cannot be undone, name the thing, and label the button with the verb ("Delete role"), not "OK". What can be undone gets an Undo instead (see Interactions).
- **Addressable:** search, filters, tabs, and pages live in the URL, so refresh, Back, and a shared link keep them.

A control that does nothing yet is not shown.

## Interactions

- **Dragging is a shortcut.** Whatever can be dragged can also be done with a button: a list people order by hand has a visible handle, plus "Move up" and "Move down" on each item. Show where the item will land, and announce its new position in a live region. Use pointer events, because the HTML `draggable` attribute does not work by touch. A drag library is a new dependency, so ask first. Uploads use `FileDropzone` (see the `js` rule).
- **Undo beats "Are you sure?".** An action that can be reversed, such as archiving, happens at once and shows a toast with Undo.
- **A switch that saves by itself changes at once,** with an Inertia optimistic update; if the server refuses, it goes back and says why. A switch inside a form waits for Save, like the other fields.
- **The control fits the choice.** On or off is a switch or checkbox. Up to about five options are radio buttons, so all are visible; more are a `Select`; a list too long to scan can be searched.
- **Fill in what the app knows,** such as the user's name or the last choice, and let them change it.
- **Repeated work is done in bulk.** Where people act on many rows at a time, the table has checkboxes, and the button names the count: "Archive 12 orders".

## Reach and motion

- Everything works by keyboard with a visible focus ring, and nothing sticky covers the focused element. An icon-only button has an `aria-label`. A layout with navigation starts with `SkipLink` and gives its content `id="main-content"`.
- A pointer target is at least 24 by 24 pixels, and 44 where a page is mostly used by touch.
- Interactions finish within 200ms or so and animate `transform` and `opacity`. `app.css` cuts CSS motion for people who ask for less; an animation started from JavaScript checks `prefers-reduced-motion` itself.
- Use `min-h-svh` for a full-height screen, because `100vh` hides content behind a phone's browser bar, and `tabular-nums` for numbers compared down a column.

## Words

Write to one person, in the fewest words, with the same name for the same thing on every screen. A button says what it does ("Create role"). Leave out "seamless", "effortless", "elevate", "unlock", and "it's not X, it's Y": a sentence that would fit any product says nothing about this one.
