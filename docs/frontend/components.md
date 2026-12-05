# Components

Owner: the anatomy, the states and the measures of each component the views share. The tokens are
in the [visual language](visual-language.md), with the states every control shares; this file
states what each component adds. A lightened or darkened fill is the token's HSV value scaled by
the factor given, and its value is computed here.

Every color change runs in `motion-fast`. A disabled control is drawn at 72% opacity.

## Button

| Part | Look |
| --- | --- |
| Box | 32 px tall, 28 when compact; padded 12 px; `radius` |
| Content | An optional icon at 16, then 8 px, then the text in `body` (12), at weight 700 when primary or selected |
| Neutral | Fill `surface-1`; `surface-2` under the pointer or with focus; `surface-selected` pressed or selected. Border 1 px in `border-soft`, `border-strong` under the pointer, `accent` with focus or selected. Text `text-primary`, `text-disabled` when disabled |
| Primary | Fill `accent`, `#ffb614` under the pointer (x1.08), `#cc8d00` pressed (/1.25); no border; text `background-0` |
| Danger | Neutral with the border and the text in `error-soft`; as primary, fill `error-soft`, `#e56767` under the pointer, `#aa4c4c` pressed |
| Pressed | The box scales to 0.97 |

## Icon button

| Part | Look |
| --- | --- |
| Box | 32x32, 24x24 when compact; `radius`; a 1 px border, `accent` with focus and transparent otherwise |
| Icon | At 20, at most 16 when compact; `accent` when active, `error-soft` for danger, `success-soft` for success |
| Fill | None at rest; `surface-2` under the pointer; `surface-selected` pressed or active. Primary: `accent`, `accent-dim` pressed |
| Pressed | The box scales to 0.94 |
| Tooltip | Below the button by default |

## Bar button

A small toolbar button: 22x22, or wide enough for its label; `radius-x-small`; a 1 px border in
`border-soft`; fill `surface-selected` under the pointer. An icon at 14, or a label in `small` (11)
and `text-secondary`. Disabled, it is drawn at 40% opacity.

## Text field

| Part | Look |
| --- | --- |
| Box | 30 px tall, or 44 with a label; 200 px wide by default; `radius`; border 1 px |
| Fill | `background-0`; `#18191c` under the pointer (x1.2); `#1b1c1f` with focus (x1.35). Read only: `background-2`, unchanged |
| Border | `border-soft`; `border-strong` under the pointer or with focus; `error-soft` on an error |
| Underline | A 2 px line at the bottom edge that grows to the full width with focus (`accent`) or on an error (`error-soft`) |
| Leading icon | Optional, at 14, 10 px from the left; `accent` with focus |
| Text | `body` (12) in `text-primary`, `text-secondary` when read only, monospace for code; 12 px from the left, 8 after an icon. Selected text on `accent-dim` |
| Placeholder | `text-muted`; it fades out when the field has text or input |
| Label | Inside the box at the text size in `text-muted`; with focus or text it rises to 5 px from the top and scales to 0.78, in `accent` with focus and `error-soft` on an error; `motion-medium` |
| Clear button | A compact `close` icon button, at most 22 px, 3 px from the right, while the field has text |
| Error | The box shakes: 4 px left, 3 px right and back, each step half of `motion-fast` |
| Caret | 2 px wide, the text size plus 4 px tall, rounded, `accent`; it holds for `motion-caret-blink`, fades out in `motion-medium`, holds for the rest of the blink, and fades in |

## Select

| Part | Look |
| --- | --- |
| Box | 30 px tall, 220 px wide by default, `radius`; fill `background-0`, `surface-2` under the pointer; border 1 px in `border-strong`, `accent` with focus or while open |
| Value | `body` (12) in `text-primary`, `text-secondary` with no value; 12 px from the left; cut in the middle |
| Chevron | `chevron-down` at 14, `chevron-up` while open, 8 px from the right; `accent` with focus or while open |
| Menu | The [menu](shell.md#menus) of the shell, with `check` on the chosen option |
| Own value | When the options allow a value of the person's own, a text field 30 px tall, 36 px below the top |

## Toggle chip

| Part | Look |
| --- | --- |
| Box | 22 px tall, at least 22 px wide, padded 12 px, `radius-x-small` |
| Text | `small` (11), monospace for code; `text-muted`, `text-secondary` under the pointer, `accent` at weight 700 when on |
| Fill | None; `surface-2` under the pointer; `surface-selected` when on or pressed |
| Border | 1 px: transparent, `border-soft` when outlined or under the pointer, `accent` when on |
| Pressed | The box scales to 0.97 |

**As a switch:** a pill 26 px tall, padded 8 px, plus 4 px; fill `background-0`, `surface-2` under
the pointer; border `border-soft`, `border-strong` under the pointer. An optional icon at 14, the
text in `small` (11), `text-primary` when on, then the track: 26x14, fully rounded, `accent` with an
`accent` border when on, `surface-2` with a `border-strong` border when off. The knob, a 10 px
circle 2 px inside the track, is `background-0` on the right when on and `text-muted` on the left
when off, and slides between them.

## Segmented control

| Part | Look |
| --- | --- |
| Frame | 32 px tall; fill `background-0`; border 1 px in `border-soft`, `accent-dim` with focus; `radius`; 3 px inside it, the segments, 2 px apart |
| Segment | Radius 4 px. Chosen: fill `frame-accent-tint` and a 1 px border in `accent-dim` |
| Content | An icon at 14, 4 px, the label in `small` (11). Chosen: `accent` at weight 600. Others: `text-secondary`, `text-primary` under the pointer. The icon is `accent` when chosen or under the pointer |
| Unusable | The segment at 45% opacity |

## Tooltip

24 px tall, padded 8 px, `radius`; fill `background-2`, a 1 px border in `border-strong`; the text
in `small` (11) and `text-primary`.

## Verdict

The result of a check or an action, in a box with `radius` filled with its color at 18% opacity:
`success-soft` when it passed, `error-soft` when it failed, `text-muted` when neutral. Padded 8 px:
the heading in `small` (11) at weight 600, in the same color (`text-primary` when neutral); 4 px
below, the message in `body` (12), or `caption` (10) monospace for code, in `text-primary` when it
passed and `text-secondary` otherwise. While the work runs, a line in `caption` and `text-muted`
takes its place. Its height changes in `motion-medium`.

## Panel parts

| Part | Look |
| --- | --- |
| Panel header | 40 px tall. The title in `panel-title` (13) at weight 700 and `text-primary`; 2 px below, the subtitle in `caption` (10) and `text-muted`; both cut with an ellipsis. At the right, 8 px apart: a compact button for the main action and a compact `close` icon button |
| Panel frame | A floating panel: fill `background-1`, a 1 px border in `border-strong`, `radius`; the content padded 12 px, and it scrolls |
| Inset surface | A sunken area: fill `background-0`, a 1 px border in `border-soft`, `radius-large`; along its top, inside the border, a 10 px shadow from black at 32% to transparent |

## Scroll bar

| Part | Look |
| --- | --- |
| Bar | 10 px wide |
| Track | `surface-2`, `radius-x-small`; at 60% opacity under the pointer or while dragged, 18% when the view shows it at rest, hidden otherwise |
| Thumb | Fully rounded, 6 px wide, 8 px under the pointer or while dragged, centered; at least 24 px tall, its length the share of the content in view; `border-strong`, `text-muted` under the pointer or while dragged. A view with nothing to scroll draws it at 55% when it shows it at rest, 35% otherwise |

## NOT VERIFIED

- The lightened and darkened fills are computed from the HSV value; the rounding of the renderer
  may differ by one unit per channel.
