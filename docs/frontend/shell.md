# Shell

Owner: how the window looks: its areas and their measures, the header, the rails, the status bar,
the menus and the dialogs. The tokens come from the [visual language](visual-language.md); each
control is drawn as [components](components.md) states. What an action does, and its keyboard
shortcut, comes from its requirement, not from this file.

## The window

- **Size:** 1280x800 at the first start; at least 800x500.
- **No system title bar.** The header draws the window controls, and its empty part is where the
  window is dragged. A 6 px band along each edge resizes the window.
- **The title:** the workspace name followed by "Kinein Vectis", or "Kinein Vectis" alone.
- **The backdrop** is `frame`, with an amber veil in the top left corner: a region 40% of the
  window wide and 280 px tall, filled with a horizontal gradient from `frame-accent-tint` to
  `frame`, under a vertical gradient from transparent to `frame`. The header, the rails and the
  status bar have no fill, so the frame reads as one piece around the island.

```mermaid
flowchart TB
    H["header, 38 px"]
    subgraph W["workspace"]
        direction LR
        RL["rail<br/>34 or 168 px"]
        subgraph I["island"]
            direction LR
            L["left area<br/>280 px, at least 220"]
            subgraph C["center"]
                direction TB
                E["editor or start screen<br/>at least 480 x 160"]
                B["bottom panel<br/>260 px, at least 160"]
            end
            R["right area<br/>300 px, at least 240"]
        end
        RR["right rail"]
    end
    S["status bar, 28 px"]
    H --- W --- S
```

- Between the header and the workspace, and between the workspace and the status bar, a gap of
  `panel-gap` (6 px).
- **The island** starts 6 px after the left rail and ends 6 px before the right rail. It is one
  rounded surface, `background-1` with `radius-large` and no border, under the left area, the
  center column and the right area.
- **The areas** are 6 px apart. A 1 px divider in `border-soft` runs along the middle of each gap,
  8 px short of the ends: between the left area and the center, between the center and the right
  area, and between the editor and the bottom panel.
- **The splitters** are the gaps themselves: under the pointer or while dragged, a 2 px line in
  `accent` appears in the middle of the gap.
- **Measures:** the left area is 280 px wide by default and at least 220; the right area 300, at
  least 240; the bottom panel 260 px tall, at least 160; the editor keeps at least 480x160. Below
  a width of 1024 px, the symbols area collapses.
- **With no workspace open,** the rails are hidden and the start screen takes the center
  ([workspace and panels](workspace-and-panels.md)).

## The header

38 px tall, on the frame. From left to right:

| Part | Look |
| --- | --- |
| Application icon | 22x22, 12 px from the left edge |
| Main menu | An icon button with `menu`, `accent` while the menu bar is open. Open, the menu titles take the header: each 28 px tall, padded 8 px, `radius`, text `medium` (13) in `text-secondary`, `text-primary` when open; fill `surface-2` under the pointer and while open. The rest of the header fades out with `motion-fast` |
| Project | A chip 32 px tall, padded 12 px, `radius`: the `project` icon at 16; the workspace name, `body` (12) at weight 600 in `text-primary`; the kind of project, `small` (11) in `text-muted`; a 6 px dot, `success-soft` while the core runs and `error-soft` when it does not; `chevron-down` at 12 |
| Context chips | The same chip: an icon at 16, a summary in `body` (12) and `text-primary`, cut with an ellipsis when short of room, and `chevron-down` at 12 (`chevron-up` while open). What does not fit goes to a `more` button, which shows a dot when a hidden chip has a warning |
| Run group | Right-aligned, 20 px before the window controls, 4 px apart: a button with the active configuration and `chevron-down`; an icon button for `run`, `stop` while running; one for `debug`, `stop` while debugging; and a 32x32 icon button with `build`, with an 8 px `accent` dot that pulses (`motion-pulse`) while a task runs |
| Window controls | Three icon buttons, 32 px wide, as tall as the header, with square corners: `minimize`, `maximize` or `restore`, `close` |

- **A chip**, at rest, has no fill and no border. Under the pointer it takes fill `surface-2` and a
  1 px border in `border-soft`; while its menu is open, fill `surface-selected`.
- **The chips slide** to their places with `motion-fast` and the standard curve when one appears or
  leaves.

## The rails

- **Width:** 34 px, or 168 px when expanded. No fill: the rail lies on the frame.
- **A rail button** is 28x28, or the rail width less 16 px when expanded, with `radius`. The icon is
  drawn at 20, 4 px from its left edge. Expanded, the label follows 8 px after the icon, in `body`
  (12) and `text-secondary`, `accent` when active, cut with an ellipsis.
- **Fill:** `surface-selected` when active, `surface-2` under the pointer, none at rest. The icon
  is `accent` when active. An area that is not available is drawn at 72% opacity.
- **The column** starts 8 px from the top, with 8 px between buttons, and ends with a `more` button.
- **The toggle** at the bottom, 8 px from the edge, is 24 px tall with `radius`: the text "‹
  collapse" when expanded and "›" when collapsed, `body` (12) in `text-muted`; fill `surface-2`
  under the pointer.
- **The right rail** is the same component, at the right edge.

## The status bar

28 px tall, on the frame, with 12 px margins and 12 px between items. It has a left group and a
right group; the left group is cut before it reaches the right one. Text is `status` (12).

| Item | Look |
| --- | --- |
| Path of the active file | Breadcrumbs, as wide as the path, up to 45% of the bar or 160 px, whichever is larger: each part in `small` (11) and `text-muted`, the last in `text-secondary`, with "›" in `text-muted` between them, 4 px apart |
| A running job | Its title in `accent`, then a track 96x4 in `surface-2`, fully rounded, filled in `accent` by its progress; with no known progress, a 28 px `accent` segment sweeps the track, each way in `motion-progress`. Its message follows in monospace and `text-muted`, at most 320 px, cut with an ellipsis; then a compact icon button with `close` that cancels it |
| Cursor | "Ln:Col" in monospace and `text-muted` |
| Language servers | A summary in `text-muted`, `error-soft` when one failed |
| IDE log toggle | A pill 20 px tall, padded 8 px, `radius`, 1 px border in `border-soft`; the text "IDE" in `text-secondary`, `accent` with fill `surface-selected` while the log is open |
| Core | A 7 px dot, `success-soft` while the core runs and `error-soft` when it does not, and a word in `text-muted` |

## Menus

- **The box:** `background-2`, a 1 px border in `border-strong`, `radius-large`, 8 px of padding;
  280 px wide, or 440 px when an item has a detail; it stays 8 px inside the window.
- **An item** is 30 px tall with `radius`. The icon, at 16, sits 12 px from the left; the label, 8
  px after it, in `body` (12) and `text-primary` (`text-disabled` when disabled); a detail in
  `small` (11), `text-muted`, cut in the middle, at most 55% of the item; the shortcut in `caption`
  (10) monospace, `text-muted`, 8 px from the right. Both turn `text-secondary` on the current item.
- **The current item** takes fill `surface-selected`, its icon turns `accent`, and a 3 px `accent`
  bar, fully rounded, grows at its left edge to the item height less 12 px.
- **A separator** is a 9 px row with a 1 px line in `border-soft`, 8 px short of each side.

## Dialogs

- **The box:** `background-2`, a 1 px border in `border-strong`, `radius-dialog`, centered in the
  window; content padded 24 px (`spacing-region`), with 12 px between blocks, and a `close` icon
  button 8 px from the top right corner.
- **Text:** the title in `headline` (20) at weight 700 and `text-primary`; the body in `body` (12)
  and `text-secondary`; technical detail in `small` (11) monospace and `text-muted`.
- **The scrim:** a dialog that takes over the window, such as the folder picker, lays `scrim` over
  everything behind it. Menus and small dialogs do not dim the window.

## NOT VERIFIED

- Slint draws a window with no system title bar and resizes it from its edges: not measured on the
  machine of reference.
- How the compositor of the machine of reference treats the drag area and the resize bands.
