# Visual language

Owner: the colors, type, spacing, shapes, icons and motion of the interface. Every view takes its
values from these tokens and never writes a literal of its own. The behavior of the views comes
from the [requirements](../requirements/functional.md) and the [architecture](../architecture/),
not from this file.

- **One theme, dark**; a light theme needs its own requirement. Every measure is in logical
  pixels, which the display's scale factor multiplies.
- **Contrast** is the WCAG 2.2 ratio, computed from the token values on 2026-12-05; WCAG asks
  4.5:1 for normal text and 3:1 for large text
  ([SC 1.4.3](https://www.w3.org/TR/WCAG22/#contrast-minimum)).

## Surfaces

The window is a **frame** with one **island** in its middle. The header, the rail and the status
bar have no fill of their own: they lie on the frame. The workspace areas (the left area, the
editor, the bottom panel) share the island, with no border, split by thin dividers
([shell](shell.md)).

| Token | Value | Role |
| --- | --- | --- |
| `frame` | `#26282c` | The window, under the header, the rails and the status bar |
| `frame-accent-tint` | `#373328` | The amber veil of the frame (the frame mixed with 8% of `accent`); the chosen segment of a segmented control |
| `background-0` | `#141517` | The deepest level: inset fields, lists inside a card, the text on an accented control |
| `background-1` | `#191a1c` | The island; a panel frame |
| `background-2` | `#1f2023` | A raised surface: a tooltip, a tile |
| `background-editor` | `#191a1c` | The value of the island; the text of a terminal cell with no background, under inverse video |
| `surface-1` | `#1e1f22` | A panel inside the island |
| `surface-2` | `#2b2d30` | The fill of a control at rest or under the pointer |
| `surface-selected` | `#33353b` | A selected row or tab; a pressed toggle |
| `border-soft` | `#2b2d30` | Dividers, the border of an inset surface |
| `border-strong` | `#3c3f44` | The border of a field, a menu, a tooltip, a panel frame |
| `scrim` | black at 75% | Behind a modal dialog |

## Text and icons

| Token | Value | On the island | On the frame | On `surface-2` | Role |
| --- | --- | --- | --- | --- | --- |
| `text-primary` | `#c8cbd0` | 10.7 | 9.1 | 8.5 | Body text, names, values |
| `text-secondary` | `#a4a8af` | 7.3 | 6.2 | 5.8 | Secondary text, an empty selection |
| `text-muted` | `#80848b` | 4.6 | 3.9 | 3.7 | Hints, captions, placeholders, panel subtitles |
| `text-disabled` | `#5a5d63` | 2.6 | 2.2 | 2.1 | Disabled text and icons |
| `icon-default` | `#b9bdc4` | 9.2 | 7.8 | 7.3 | A stroke icon at rest |
| `icon-hover` | `#e2e4e8` | 13.7 | 11.6 | 10.8 | A stroke icon under the pointer |

`text-muted` falls below 4.5:1 on the frame and on `surface-2`; `error-soft`, below
it on the frame (3.9).

## Accent and states

| Token | Value | On the island | Role |
| --- | --- | --- | --- |
| `accent` | `#ffb000` | 9.5 | The active item, the focus border, the accented control, the caret of a field |
| `accent-active` | `#ffc93d` | — | The terminal caret |
| `accent-dim` | `#b97900` | 4.8 | A pressed accented icon button; the border of a segmented control; selected text in a field |
| `error-soft` | `#d45f5f` | 4.6 | Error: diagnostics, a failed job, an invalid field |
| `warning-soft` | `#e6b84a` | 9.4 | Warning |
| `success-soft` | `#7ccf6a` | 9.1 | Success |
| `info-soft` | `#5c8dff` | 5.6 | Information; an LSP hint or note |

The states every control shares; each component states its own in [components](components.md):

| State | Drawing |
| --- | --- |
| Hover | Fill `surface-2`; a stroke icon in `icon-hover` |
| Pressed | Fill `surface-selected`; an accented control darkens, as its component states |
| Selected or active | Fill `surface-selected`; the icon in `accent` |
| Focus | A 1 px border in `accent` |
| Error | The border and the label in `error-soft` |
| Disabled | The whole control at 72% opacity; text and icons in `text-disabled` |

## Code

Each kind of range the core sends is drawn in one color; the contrast is on the island, `#191a1c`:

| Kind | Value | Contrast |
| --- | --- | --- |
| Keyword | `#ffbb00` | 10.3 |
| String | `#7fbf7f` | 8.0 |
| Comment | `#8f8a7c` | 5.1 |
| Number | `#7aa2d8` | 6.6 |
| Macro, attribute | `#d16d6d` | 5.1 |
| Type, module | `#5fb3ac` | 7.1 |
| Function, method | `#d8a657` | 7.9 |
| Variable | `#cdd6e4` | 11.9 |
| Field, enum member | `#b48ead` | 6.1 |
| Background of a search match | `#4a3a12` | — |
| Background of the current search match | `#8a6a1a` | — |

## Terminal

The 16 colors of the terminal, normal (0 to 7) and bright (8 to 15):

| | Black | Red | Green | Yellow | Blue | Magenta | Cyan | White |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Normal | `#171b21` | `#d05f5f` | `#78aa98` | `#d0b05f` | `#6f93c0` | `#b07fb0` | `#5fb0b0` | `#a9a39a` |
| Bright | `#3a414a` | `#ff7f7f` | `#91c5b0` | `#ffd77f` | `#8fb0e0` | `#d09fd0` | `#7fd0d0` | `#e7e2d8` |

- Indices 16 to 231 are a 6x6x6 cube, with the levels 0, 95, 135, 175, 215 and 255; indices 232 to
  255 are the grey ramp `8 + 10n`, for n from 0. A 24-bit color is drawn as it comes.
- A cell with no foreground takes `text-primary`; a cell with no background lets the panel show
  through. Inverse video swaps the two.

## Brand

The colors of the application icon, and the only colors of the start screen
([workspace and panels](workspace-and-panels.md)): `brand-ink` `#0f1215`, `brand-slate` `#45494f`,
`brand-amber-deep` `#a25b00`, `brand-amber` `#fbb119` and `brand-ember` `#231203`.

`welcome-gradient`, from `brand-ink` to `brand-ember`, interpolated in OKLab at the positions 0,
0.16, 0.33, 0.5, 0.67, 0.84 and 1 (recomputed on 2026-12-05): `#0f1215`, `#121213`, `#161210`,
`#19130d`, `#1d1209`, `#201206`, `#231203`.

## Type

- **Interface:** Noto Sans, embedded in the frontend, in the weights 400, 600 and 700, so the
  interface does not depend on the fonts of the system (the maintainer's decision of 2026-12-05).
  A font a `.slint` file imports "instructs the Slint compiler to include the font"
  ([fonts](https://docs.slint.dev/latest/docs/slint/guide/development/fonts/)). Under the SIL Open
  Font License 1.1 the fonts "can be bundled, embedded, redistributed and/or sold with any
  software" ([OFL.txt](https://github.com/notofonts/latin-greek-cyrillic/blob/main/OFL.txt)).
- **Code and terminal:** the generic monospace family, which fontconfig resolves to DejaVu Sans
  Mono on the machine of reference (`fc-match`, 2026-12-05).

| Role | Size | Role | Size |
| --- | --- | --- | --- |
| `micro` | 9 | `subtitle` | 15 |
| `caption` | 10 | `headline` | 20 |
| `small` | 11 | `display` | 22 |
| `body` | 12 | `hero` | 40, the title of the start screen |
| `medium` | 13 | `status` | 12, the status bar |
| `large` | 14 | `tree`, `terminal`, `panel-title` | 13 |
| `editor` | 14 by default; a setting (FR-SET-01) | | |

## Spacing and shapes

| Token | Value | Token | Value |
| --- | --- | --- | --- |
| `spacing-x-small` | 4 | `radius-x-small` | 3, a key cap |
| `spacing-small` | 8 | `radius` | 5, controls |
| `spacing-medium` | 12 | `radius-large` | 8, the island, the rails, an inset surface |
| `spacing-large` | 16 | `radius-dialog` | 12, a dialog |
| `spacing-region` | 24 | `panel-gap` | 6, between the frame and the island, and between areas |

## Icons

**The stroke family**, one drawing per name:

- Grid 24x24, live area from 2 to 22. Stroke 2.0 on the grid, round caps and joins; rectangles
  with a corner radius of 1.5 to 2.5, never a sharp corner. A dot is a zero-length stroke.
- A filled shape only where the shape is the sign: run, stop, the head of the build hammer, the
  dots of "more".
- Drawn at 16, 20, 24 or 28 px, in `icon-default`; `icon-hover` under the pointer, `accent` when
  active, the state color for an error, a warning or a success, and `text-disabled` when disabled.
- One metaphor per action, never repeated between neighboring areas. No drawing copies a
  trademark or a third-party set.
- The names: `add`, `back`, `check`, `chevron-down`, `chevron-up`, `chevron-right`, `close`,
  `trash`, `external`, `expand`, `collapse`, `menu`, `save`, `rename`, `goto`, `layers`, `undo`,
  `copy`, `paste`, `cut`, `more`, `refresh`, `search`, `locate`, `pin`, `eye`, `eye-off`, `help`,
  `settings`, `configure`, `minimize`, `maximize`, `restore`, `file`, `documents`, `folder`,
  `project`, `outline`, `home`, `desktop`, `download`, `drive`, `recent`, `git`, `branch`, `pull`,
  `push`, `build`, `run`, `stop`, `debug`, `test`, `terminal`, `problems`, `warning`, `tools`,
  `cpu`, `embedded`.

**File types:** a sheet with a folded corner, filled `#202832` and stroked `#91a0af` at 1.35, with
the corner in the color of the type and its mark inside, drawn for 16 and 20 px. A type with no
drawing gets the `file` icon.

| Type | Corner | Mark |
| --- | --- | --- |
| Rust source | `#e98652` | A gear in `#e98652` |
| `Cargo.toml` | `#e98652` | A crate in `#e99b54` |
| Markdown | `#91a0af` | A mark in `#d6dde5` |
| YAML | `#c58cf2` | A mark in `#c58cf2` |
| From the C level: C, C header, C++, C++ header, `CMakeLists.txt` | `#55aaff` | A letter in `#62b4f5`; the CMake file, three triangles in `#e05252`, `#55aaff` and `#63c174` |
| From the C level: Makefile | `#52bce8` | A mark in `#54c8d8` |

**The tree folders** are two images, closed and open, in their own colors, never tinted. **The
application icon** is the amber icon, with a 1254x1254 master and a 64x64 size.

## Motion

| Token | Duration | Use |
| --- | --- | --- |
| `motion-fast` | 110 ms | Hover, toggle, appear |
| `motion-medium` | 180 ms | A gesture that is seen: the focus line that grows, the label that rises |
| `motion-caret-blink` | 520 ms | The caret's blink |
| `motion-pulse` | 600 ms | Each half of the pulse of a running action: opacity from 1 to 0.3, and back |
| `motion-progress` | 900 ms | Each sweep of an indeterminate progress bar |
| `motion-wave` | 14 s per cycle, at 20 steps per second | The wave of the start screen |

Every animation takes its duration from this table, and its curve: the standard cubic ease-out,
`1 - (1 - t)^3`, or the pendulum sine ease-in-out, `(1 - cos(pi t)) / 2`.

## NOT VERIFIED

- The geometry of the icons, file type marks included, and the two folder images are not here yet.
- How Slint renders Noto Sans and DejaVu Sans Mono against the reference: the screenshots of the
  maintainer are the check.
