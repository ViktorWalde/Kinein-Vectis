# Editor view

Owner: how the editor area looks: the pane, the tabs, the text with its gutter and ranges, the find
bar, the popups at the caret, the banners and the symbols area. The tokens are in the
[visual language](visual-language.md) and the controls in [components](components.md). What the
editor does with a key, a range or a file comes from the [editing](../architecture/editing.md)
architecture and the requirements.

## The pane

The editor pane is one surface in the center of the island: fill `surface-1`, `radius-large`.

```mermaid
flowchart TB
    T["tab bar, 36 px"]
    N["banners, when there are any"]
    subgraph A["text area and symbols area"]
        direction LR
        subgraph X["text area, an inset surface"]
            direction LR
            G["gutter"] --- C["text"] --- S["scroll bar"]
        end
        O["symbols area<br/>220 px"]
    end
    T --- N --- A
```

- The tab bar keeps 8 px from the edges of the pane; each banner keeps 8 px from the sides and 4 px
  from what is above it; the text area keeps 8 px from every side.
- The text area is an [inset surface](components.md#panel-parts): `background-0`, a 1 px border in
  `border-soft`, `radius-large` and the shadow along its top. Every color of code is drawn on it.
- With no file open, the text area holds one centered message, at the `editor` size and in
  `text-muted`, at most 480 px wide.

## Tabs

| Part | Look |
| --- | --- |
| Bar | 36 px tall, absent with no file open; the tabs, 2 px apart, centered 4 px above its bottom edge |
| Tab | 28 px tall, `radius-large`. Fill `surface-selected` when active, `surface-2` under the pointer, none at rest |
| Width | The label plus 64 px, from 84 to 220 px. When the tabs do not fit, all share the bar equally, at least 84 px each |
| Active mark | A 2 px `accent` line, fully rounded, along the bottom edge, 8 px short of each side |
| Icon | The [file type](visual-language.md#icons) at 16, 8 px from the left |
| Label | 4 px after the icon, `body` (12), cut with an ellipsis; `text-primary` at weight 600 when active, `text-secondary` otherwise |
| Close | A 24x24 icon button with `close`, 2 px from the right, on the active tab and under the pointer |
| Modified | A dot "●" in `small` (11) and `accent`, in the place of the close button, which takes its place under the pointer |
| Dragged | The tab being moved is drawn at 40% opacity |

## The gutter

From left to right, 8 px from the top and the bottom of the text area and 4 px from its left:

| Lane | Width | Look |
| --- | --- | --- |
| Marks | 28 px | A change bar at the left edge, 3 px wide and the height of the line: `success-soft` for an added line, `info-soft` for a changed one; a removed line is a 3x3 mark in `error-soft`. A coverage bar, 3 px wide, 4 px from the left: `success-soft` covered, `error-soft` not covered. The fold mark, "▾" open or "▸" folded, 5 px from the left, at the `editor` size less 3, in `text-muted`. A breakpoint, an 8 px circle in `error-soft` with a 1 px border in `background-0`, 14 px from the left. On the line of the caret, when it has a diagnostic, the light bulb emoji (U+1F4A1) at the `editor` size less 3, 4 px from the left |
| Annotations | 130 px, when shown | Monospace at the `editor` size less 3, in `text-muted`, cut with an ellipsis |
| Diagnostics | 14 px | An 8 px circle, centered, in the color of the severity, with a 1 px border in `background-0` |
| Line numbers | The digits of the last line, at least 2, plus 6 px | Monospace at the `editor` size less 2, right-aligned 6 px from the edge |

- **A line number** is `text-muted`; `text-primary` on the line of the caret; the color of the
  severity on a line with a diagnostic, at weight 700 for an error; `accent` on the line where the
  debugger stopped.
- **Severity colors:** `error-soft` for an error, `warning-soft` for a warning, `info-soft` for
  information, a hint or a note.

## The text

- **Text:** monospace at the `editor` size, in `text-primary`, with no wrap; it starts 8 px after
  the gutter. Each range the core sends takes the color of its kind
  ([visual language](visual-language.md#code)).
- **The line of the caret:** fill `surface-selected` across the whole width, hidden while there is
  a selection. On it, the comment and macro colors fall to 3.6:1, the field color to 4.3:1 and the
  number color to 4.7:1.
- **The selection:** fill `accent-dim`, with the text in `text-primary` (2.2:1).
- **The line where the debugger stopped:** fill `accent-dim` at 35% opacity.
- **Search matches:** the background of each match `#4a3a12`; the current match `#8a6a1a`, under
  which `text-primary` is 3.1:1.
- **A diagnostic range:** a wavy underline, at least one character long: `#d16d6d` for an error,
  `#ffbb00` for a warning, `#7aa2d8` for a note. The colors of the text under it stay.
- **The scroll bar** is the [scroll bar](components.md#scroll-bar) at the right edge of the text.

## The find bar

At the top right of the pane, level with the top of the text area, 8 px below the tab bar and the
banners, and 16 px from the right; at most 460 px wide. Fill `background-2`, a 1 px border in
`border-strong`, `radius`; 8 px of padding and 8 px between rows.

| Row | Look |
| --- | --- |
| Find | A text field 26 px tall; then, 4 px apart, three toggle chips, "Aa" (match case), "W" (whole word) and ".*" (regular expression), and three bar buttons, `chevron-up`, `chevron-down` and `close` |
| Replace | When replacing: a text field 26 px tall and two bar buttons with labels, for one and for all |
| Status | When there is one: `caption` (10) in `text-muted`, `error-soft` for an invalid expression |

## Popups at the caret

A popup opens 4 px below the line of the caret, or above it when it does not fit below, and keeps
8 px inside the pane. Each has fill `background-2`, a 1 px border in `accent-dim`, `radius` and 8 px
of padding; the current row takes fill `surface-2`.

| Popup | Look |
| --- | --- |
| Completion | At most 400 px wide and 224 px tall; rows 24 px tall, 8 px apart inside: the kind, 52 px wide, in `micro` (9) and `accent`; the label in monospace `body` (12) and `text-primary`; the detail in `caption` (10) and `text-muted`, cut with an ellipsis |
| Actions | At most 420 px wide and 224 px tall; rows 24 px tall: the kind, 64 px wide, in `micro` (9) and `accent`; the title in `body` (12) and `text-primary`. With no action, one centered line in `small` (11) and `text-muted` |
| Usages | At most 420 px wide and 260 px tall: a 20 px header with the title in `small` (11), weight 700, `text-primary`, and a compact `close` icon button; rows 22 px tall, each place in monospace `small` (11) and `accent`, cut in the middle |
| Hover | At most 460 px wide and 180 px tall, 12 px of padding; monospace `small` (11) in `text-primary`, wrapped anywhere; it scrolls |
| Diagnostic | Under the line, 8 px after the gutter: fill `background-2`, a 1 px border in `border-strong`, `radius`, 8 px of padding; the message at the `editor` size less 2 in `text-primary`, wrapped at 420 px |

## Small dialogs

Go to line (300 px wide) and rename (360 px wide) sit in the middle of the pane, with no scrim:
fill `background-2`, a 1 px border in `accent`, `radius`, 12 px of padding and 8 px between
blocks. The title in `body` (12) at weight 700 and `text-primary`; a text field 30 px tall; a hint
in `caption` (10), `text-muted` for go to line and `error-soft` for a rename that cannot apply.

## Banners

| Banner | Look |
| --- | --- |
| A file changed or removed on disk | 38 px tall; fill `surface-2`, a 1 px border in `warning-soft`, `error-soft` when the file can no longer be watched; `radius`. The message in `small` (11) and `text-primary`, 12 px from the left, cut with an ellipsis; at the right, 8 px apart, two compact buttons 24 px tall and a compact `close` icon button |
| A file shown read only | 28 px tall; fill `surface-2`, `radius`; the reason in `status` (12) and `text-primary`, 8 px from the sides, cut with an ellipsis |

## The symbols area

At the right of the text area, 220 px wide, past a splitter one `panel-gap` wide; 8 px from the top,
the right and the bottom of the pane. It collapses below a width of 1024 px ([shell](shell.md)).

| Part | Look |
| --- | --- |
| Box | Fill `background-1`, a 1 px border in `border-soft`, `radius` |
| Header | 30 px tall: the title in `tree` (13) at weight 700 and `text-primary`, 8 px from the left; a compact `chevron-down` icon button, 24x24, 4 px from the right |
| Filter | A text field 30 px tall with the `search` icon |
| Row | 25 px tall; fill `surface-2` under the pointer. Indented 14 px per level: the disclosure, "▾" open or "▸" closed, in `text-muted`; 16 px further, the name in monospace and `text-secondary`, at the `tree` size less 1 (12); at the right, 8 px from the edge, the kind in `text-muted` at the `tree` size less 3 (10) |
| Empty | One centered line at the `tree` size less 1, in `text-muted` |

## NOT VERIFIED

- The caret of the editor: the reference draws the standard caret of its text component, and its
  width, color and blink are not measured; the screenshots of the maintainer decide.
- How Slint draws the light bulb emoji: Noto Sans, the embedded font, has no color emoji.
- How Slint draws a wavy underline under a range.
