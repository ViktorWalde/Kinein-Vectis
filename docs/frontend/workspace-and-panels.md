# Workspace and panels

Owner: how the start screen, the folder picker, the workspace tree and the bottom panel look. The
tokens are in the [visual language](visual-language.md), the controls in
[components](components.md) and the areas of the window in the [shell](shell.md). What each action
does comes from its requirement.

## The start screen

With no workspace open, the start screen takes the center of the island: fill
`background-editor`, `radius-large`, and a 2 px `accent` border while a folder is dragged over it.

**The backdrop** is `welcome-gradient`, from top to bottom, under three crests. A crest is a circle
1.1 times the height of the screen, stretched sideways around its center, filled from top to
bottom with its color fading to transparent; it drifts sideways by a share of the width and upward
by some pixels, each by the pendulum curve.

| Crest | Color, opacity at the top | Stretch | Start, x and y | Drift, x and y | Period, x; y is 0.7 of it |
| --- | --- | --- | --- | --- | --- |
| 1 | `brand-slate`, 30% | 2.6 | -15% of the width, 52% of the height | 10%, 14 px | `motion-wave` x 1.4 |
| 2 | `brand-amber-deep`, 22% | 2.2 | 35%, 66% | -16%, 22 px | `motion-wave` |
| 3 | `brand-amber`, 10% | 3.0 | 5%, 78% | 20%, 16 px | `motion-wave` x 0.8 |

A crest goes from one end of its drift to the other in its period and comes back in the same time;
the positions are updated 20 times a second. A switch with the `pulse` icon, 12 px from the top
right corner, stops the wave.

**The content** is one column, at most 720 px wide and 24 px from the sides, centered, with 16 px
between blocks:

| Block | Look |
| --- | --- |
| Mark | A 26x26 box with `radius` and a 1 px `accent` border, the application icon at 16 inside; 8 px after it, a label in `caption` (10) monospace at weight 600, `accent`, with 1.2 px between letters |
| Line | `large` (14) in `text-secondary` |
| Title | `hero` (40) at weight 700 in `text-primary`, with a line height of 1.05 |
| Text | `medium` (13) in `text-secondary`, with a line height of 1.25 |
| Actions | Three tiles of equal width, 12 px apart |
| Recent workspaces | The card below |

- **A tile** is 92 px tall with `radius-large`: fill `background-1`, `surface-2` under the pointer;
  a 1 px border in `border-soft`, `border-strong` under the pointer; on the main tile, `accent-dim`
  and `accent`. The icon at 22, 12 px from the top left corner, `accent` on the main tile; the title
  8 px after it in `large` (14) at weight 600 and `text-primary`; the description at the bottom, 12
  px from the edges, in `caption` (10) and `text-muted`, at most two lines.
- **The card** has fill `background-1` at 86% opacity, a 1 px border in `border-soft`,
  `radius-large`, 12 px of padding and 4 px between its parts. The header, 28 px tall: the title in
  `panel-title` (13) at weight 700 and `text-primary`, then a pill 16 px tall in `surface-2` with
  the count in `micro` (9) and `text-secondary`, and a compact button at the right. With no
  workspace, a 44 px row: the `recent` icon at 18 and a line in `small` (11) and `text-muted`. A
  footer row 28 px tall, when some are hidden: a note in `caption` (10) and `text-muted` and a
  compact button. An error in `caption` (10) and `error-soft`.
- **A recent workspace** is a row 46 px tall with `radius`, 2 px from the next: fill
  `surface-selected` pressed, `surface-2` under the pointer or the keyboard, none at rest; at 72%
  opacity when its folder is missing. A 3 px `accent` bar, fully rounded, grows at the left edge to
  the row height less 14 px. A 30x30 box with `radius`, fill `background-0` and a 1 px border in
  `border-soft` (`accent` when pinned), 12 px from the left, holds the `project` icon at 16. Then,
  10 px after, the name in `small` (11) at weight 600 and `text-primary` (`warning-soft` when
  missing), over the path in monospace `micro` (9) and `text-muted`, cut in the middle. At the
  right: the time since it was last opened, in `caption` (10) and `text-muted`, or "Enter ↵" in
  `accent` on the row of the keyboard; a compact `pin` icon button, shown under the pointer and on a
  pinned row; a compact `close` icon button, under the pointer.

## The folder picker

| Part | Look |
| --- | --- |
| Frame | `scrim` over the window; the card fades in with `motion-fast` and the standard curve |
| Card | 720 px wide, 980 while browsing, and 680 px tall at most while browsing; never larger than the window. Fill `surface-1`, a 1 px border in `border-soft`, `radius-dialog`, 16 px of padding, 12 px between blocks |
| Header | The title at weight 700 in `text-primary`, at the `headline` size less 4 (16); the subtitle in `small` (11) and `text-muted`; a compact `close` icon button at the right |
| Browser | An inset area: fill `background-0`, a 1 px border in `border-soft`, `radius-large`. A places column, 176 px wide when the browser is at least 640 px wide; the rest padded 8 px |
| Place | A row 30 px tall with `radius`: the icon at 16, 8 px from the left; the label 8 px after it in `body` (12), `text-primary` when current and `text-secondary` otherwise. Fill `surface-selected` when current, `surface-2` under the pointer |
| Path bar | 32 px tall: three icon buttons with `back`, the second turned 180 degrees and the third 90 degrees, 2 px apart; the breadcrumbs, 8 px from each side; at the right, `add` and `eye` (`eye-off` while hidden files are hidden), active while they show |
| Folder | A row 34 px tall with `radius`: the icon at 18, 12 px from the left, at 55% opacity for a hidden folder; the name 12 px after it in `tree` (13), `text-primary` selected, `text-secondary` otherwise, `text-muted` hidden. Fill `surface-selected` selected, `surface-2` under the pointer; a 1 px `accent-dim` border on the selected row while the list has focus |
| Kind badge | At the right of a folder that holds a project: a pill 22 px tall, fill `background-2`, a 1 px border in `border-soft` (`accent-dim` for more than one kind), with the `layers` icon at 14 in `accent`, the icon of the kind at 14 and its name in `small` (11) and `text-secondary`, 4 px apart |
| Footer | Under the list, a line in `caption` (10) and `text-muted`. Then a row 32 px tall: the chosen path in monospace `caption` (10) and `text-muted`, right-aligned and cut in the middle, and two buttons 32 px tall, 8 px apart. An error above it in `small` (11) and `error-soft` |

## The workspace tree

The tree takes the left area: fill `background-1`, `radius-large`, 8 px of padding and 8 px
between its parts; a 2 px `accent` border while a drop targets the root.

- **The header:** the workspace name in `body` (12) at weight 600 and `text-primary`, cut with an
  ellipsis; then four icon buttons 22x22, 8 px apart: `file`, `folder`, `refresh` and `close`.
- **A row** is 24 px tall with `radius`, indented 8 px plus 12 px per level. The disclosure, 12 px
  wide, "▾" open or "▸" closed, in `tree` (13) and `accent`; then, 4 px apart, the
  [file-type](visual-language.md#icons) icon at 20 and the name in `tree` (13).
- **The name** of a folder is `text-primary`; of a file, the color of its status in version
  control: `text-secondary` with none, `success-soft` added or new, `info-soft` changed,
  `error-soft` in conflict, `text-disabled` deleted. A folder the core marks as generated, such as
  `target/`, takes `text-muted` for its disclosure and name, and its icon is drawn at 55% opacity.
- **Fill:** `surface-selected` selected; `surface-2` under the pointer or as a drop target. A 1 px
  `accent` border on the row of the keyboard; a 2 px border on the drop target, `accent`, or
  `error-soft` with a label in `caption` (10) at weight 700 when a folder would go into itself.
- **A run button,** a 22x22 icon button with `run`, 4 px from the right, on a file that runs, under
  the pointer or selected.
- **Dragging:** the dragged rows at 45% opacity; under the pointer, a pill 28 px tall, padded 12 px,
  fill `surface-2`, a 1 px `accent` border, the name in `body` (12) at weight 700 and
  `text-primary`, and a 16 px pill with the count when more than one moves.

## The bottom panel

Fill `surface-1`, `radius-large`, and a 1 px `accent-dim` border while it has focus. The tab strip
sits 8 px from the top and the sides; the panels sit in an [inset
surface](components.md#panel-parts) 8 px from the edges, each 4 px inside it.

| Part | Look |
| --- | --- |
| Tab | 24 px tall, padded 8 px, `radius`, 2 px apart. Fill `surface-selected` when active, `surface-2` under the pointer. The icon at 13, `accent` when active; 4 px; the label in `small` (11), `text-primary` at weight 600 when active and `text-secondary` otherwise |
| Tab marks | A count: a pill 14 px tall, padded 4 px, at 90% opacity, with the number in `micro` (9) at weight 700 and `background-0`; `error-soft` with errors and `warning-soft` with warnings only on Problems, `success-soft` or `error-soft` on Tests, `accent` elsewhere. The `pin` icon at 10 on a pinned tab. A 6 px `success-soft` dot on Terminal while a process runs. A dragged tab at 40% opacity |
| Strip actions | At the right, 8 px apart: a compact button where the panel has one, and a compact `close` icon button |
| Terminal sessions | A row 22 px tall, 4 px below the strip and 8 px from the left, 8 px apart: chips 20 px tall, padded 8 px, `radius-x-small`, a 1 px border in `border-soft`, fill `surface-selected` on the current one; the title in `caption` (10) at weight 700, `accent` on the current one and `text-secondary` otherwise; a 6 px `success-soft` dot while a command runs; `close` at 14. Then a compact 22x22 icon button with `add` |
| Terminal | Padded 8 px. Each cell in monospace at the `terminal` size, in the [terminal colors](visual-language.md#terminal), bold, italic or underlined as it comes, with no ligatures. The selection: `accent` at 28%. An empty terminal shows one centered message in monospace and `text-muted` |
| Terminal cursor | `accent-active`: a bar as tall as the line and `max(2, round(0.18 x cell width))` px wide, with a 1 px radius; a block as large as the cell, at 72% opacity; or an underline as thick as the bar. A bar or an underline is at 95% opacity. A blinking cursor goes to 29% of its opacity and back, each way in `motion-caret-blink`. It hides while the view is scrolled back |
| Problems | Rows 2 px apart, the line plus 8 px tall, `radius`, `surface-2` under the pointer; 8 px apart: an 8 px dot in the color of the severity; the place, `file:line`, in monospace `small` (11) and `accent`, at most 40% of the row, cut in the middle; the code in monospace `caption` (10) and `text-muted`, at most 20%; the first line of the message in `small` (11) and `text-primary`, cut with an ellipsis; a compact button at the right when a step can fix it |
| Search | A text field 30 px tall with the `search` icon, and a toggle chip 30 px tall for the case; a status line in `caption` (10) and `text-muted`. When replacing, a row 30 px tall: a text field and a button, and the result in `caption` (10), `success-soft` or `error-soft`. The results, 8 px below, rows as in Problems: the place in monospace `small` (11) and `accent`, the line in monospace `small` (11) and `text-primary`, cut |
| Jobs | Rows 34 px tall, 2 px apart, `radius`, `surface-2` under the pointer; 12 px apart: an 8 px dot in the color of the state; the title in `small` (11) at weight 700 and `text-primary` over the detail in monospace `caption` (10) and `text-muted`; the state in `caption` (10) at weight 700 in its color; the risk in monospace `caption` (10) and `warning-soft` when it is not low. The state colors: `success-soft` done, `error-soft` failed or cancelled, `warning-soft` with warnings or cancelling, `info-soft` otherwise |
| Tests | A header: a button and the summary in `small` (11) at weight 700 and `text-secondary`. Rows 20 px tall, 1 px apart: a 7 px dot, `success-soft` passed, `error-soft` failed, `warning-soft` ignored, `text-muted` otherwise; 8 px after, the name in monospace `small` (11), `text-primary` when failed and `text-secondary` otherwise; a `run` icon button at the right. The output of a test, under a 1 px line in `border-soft`, takes 45% of the panel height, in monospace `small` (11) and `text-secondary` |
| Build output and IDE log | One line per row in monospace `small` (11) and `text-secondary` |
| Empty | Every list shows one centered line in `small` (11) and `text-muted` |

## NOT VERIFIED

- How Slint draws the wave: a stretched circle with a vertical gradient, at 20 updates a second,
  is not measured on the machine of reference, neither its cost in processor time.
- How Slint draws terminal cells with no ligatures in DejaVu Sans Mono.
