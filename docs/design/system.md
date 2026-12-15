# The NØNOS design system

One system for every screen NØNOS draws: the desktop, its apps, the
installer, the City. It lives in the toolkit (`userland/toolkit`), linked
into every app; an app draws with its widgets and tokens and names no
colour, size or duration of its own. This page is the one
specification of the system. Every value below is read from the code it names; when the
two disagree, the code is right and this page is the bug. The pages under
`docs/userland/design-system/` go deeper on each part.

## 1. Principles

- **Every light means something.** Colour, motion and emphasis carry state;
  decoration that says nothing is not drawn. The City is the extreme case:
  a lit window is a passing test, a magenta edge an agent at work.
- **Readable first.** Text never goes below its floor, every text colour
  meets its contrast ratio on every ground it sits on, and high contrast
  holds 7:1 everywhere.
- **Logical pixels.** Every size is designed at 1x and scaled once, by the
  scale of the display, at draw time. Nothing counts characters or hard-codes a
  screen size.
- **One way to do a thing.** One spacing scale, three text sizes, three
  motion durations, one widget per control.

## 2. Colour

Roles, by what a colour is for (`design/roles.rs`, values in
`design/roles_set.rs`):

| Role | Ink (dark) | Paper (light) | High contrast | Use |
|---|---|---|---|---|
| `ground` | `#0A0B0D` | `#F2F3F7` | `#000000` | the window ground |
| `surface` | `#101215` | `#FFFFFF` | `#000000` | cards, panels |
| `raised` | `#16181B` | `#E8E9EE` | `#141414` | menus, popovers |
| `text` | `#F2F3F7` | `#0A0B0D` | `#FFFFFF` | body text, 7:1 |
| `text2` | `#B3B4B7` | `#45474D` | `#FFFFFF` | secondary text, 7:1 |
| `text3` | `#8A8B8F` | `#63656B` | `#E6E6E6` | metadata, 4.5:1 |
| `rule` | `#26282B` | `#D5D7DD` | `#FFFFFF` | dividers (decoration) |
| `edge` | `#62646A` | `#7E8188` | `#FFFFFF` | control outlines, 3:1 |
| `accent` | `#66FFFF` | `#007C82` | `#FFFF00` | NØNOS cyan |
| `select` | `#12302F` | `#DCEFF0` | `#333300` | a selected row, beside a 2 px accent edge |
| `ok` / `warn` / `bad` | `#5EE0A0` / `#FFB547` / `#FF6B6F` | `#17703F` / `#8A5A00` / `#C4262E` | `#66FF99` / `#FFD24D` / `#FF8A8A` | semantic states |

Themes: ten schemes (`theme/schemes/table.rs`): Ink, Slate, Nord, Dracula,
Solarized Dark, Mono, Forest, Sunset, Paper, Light, plus high contrast. The
person picks one in Settings and every app follows it
(`app_skeleton/src/runner/theme_follow.rs`).

Signals, for a state a screen shows as data (`design/signal.rs`): one
colour each for healthy (the accent; `#006A70` in Paper), working (a magenta:
Ink `#FF5CE1`, Paper `#A31478`, high contrast `#FF99F0`), waiting (`warn`),
failing (`bad`) and idle (`text3`). The City, dashboards and job lists use
these and no others.

Enforced by `theme_proofs` (296 tests: every ratio in the table on every
ground, every widget in every scheme, every signal on ground, surface and
raised) and by `scripts/check_ui_literals.py` and the static checks'
colour-literal baselines, which fail an app that writes an ARGB literal.

## 3. Type

| Role | Size (logical px) | Use |
|---|---|---|
| `TextRole::Body` | 17 | ordinary text |
| `TextRole::Title` | 21 | the title of a page or card |
| `TextRole::Headline` | 26 | the largest heading on a screen |

`design/text_role.rs`. No text is drawn under its floor: 14 px for the
proportional face, 12 px for monospace (`font/ttf/readable.rs`,
`MIN_UI_PX`, `MIN_MONO_PX`), before the text-size setting of the person and the
display scale. Text is measured with the TrueType metrics; a line too long
for its box is cut with `…`.

## 4. Space and size

One spacing scale, in logical pixels (`design/spacing.rs`,
`SPACE = [4, 8, 12, 16, 24, 32, 48, 64]`); its first five steps are named
`xs sm md lg xl` (`SpacingScale::STEPS`). Dense rows use the low end;
screens that ask for consent, money or a disk use the high end. No other
spacing number belongs in app code.

Fixed sizes (`design/size.rs`): control height 36, row 44 (66 with a
note), card head 48 (74), navigation bar 38, tabs 32, pill 26, menu row
32, table row 32, switch 42 by 24, icon 18, control radius 8, card radius
12, the radius of a pill half its height. Widest: field 236, tooltip 320, toast
360, menu 320, dialog 440.

## 5. Motion

Three durations (`design/motion.rs`): a hover or press answers in 90 ms
(`QUICK_MS`), a menu, toast or popover arrives in 180 ms (`SETTLE_MS`), a
window, or the Launchpad of a `desktop-dock` build (no image), moves in 260 ms
(`MOVE_MS`); anything leaving takes two thirds of its arrival (`leave_ms`). Motion only explains a change of
state. With animations off, everything lands at its end at once
(`animation::enabled`). In the City nothing moves unless a record moves it.

## 6. Icons

94 icons as masks (`icons/all.rs`, `IconId::ALL`; drawn by `icons/draw.rs`), drawn at any
size in any ink, so an icon takes the colour of the text or role beside it.
An icon never carries meaning alone: a control with an icon has a label or
a tooltip.

## 7. Components

Every control is a widget in `nonos_toolkit::widgets`; an app keeps no
private widget. Each has `new`, builders, `draw` into a rect and `hit`, and
its painter and hit test share one geometry function, so a click lands on
what was drawn. The catalogue (`docs/userland/design-system/widget-list.md`):

- Text and structure: `Label`, `SectionHeader`, `Separator`, `Card`,
  `Column`, `Row`.
- Controls: `Button` (kinds Primary, Secondary, Plain, Quiet, Danger,
  Tonal), `IconButton`, `Switch`, `Checkbox`, `Radio`, `Slider`, `Field`.
- Navigation and lists: `NavItem`, `Tabs`, `Menu`, `Table`, `Scrolled`,
  `Scrollbar`.
- Feedback: `Pill` (with a status dot), `Progress`, `Toast`, `Tooltip`,
  `Dialog`.

## 8. Scaling (U2)

Each process draws at one display scale, in quarters of a pixel
(`design/scale.rs`; 4 is 1x, 8 is 2x), set by the app skeleton from the
display (`app_skeleton/src/runner/chrome.rs`, rule in
`capsule_install/brand/src/scale_rule.rs`): by the display shorter side,
2x from 2160 rows, 1.5x from 1440, 1.25x from 1000, else 1x. Every logical
size goes through `scale().px`, every type size through `scale().font`,
hairlines through `scale().hair` (never under 1 px).

Open, as U2 asks: the rule reads the display pixels, not its size, so a
1080p, 1440p and 4K panel read at the same physical size only at the panel
sizes it assumes (about 24, 27 and 27 inches). The display EDID gives its
physical size; scaling from pixels per inch closes the gap.

## 9. Accessibility (U5)

- Contrast floors as in section 2, proved per scheme and per widget.
- High contrast: 7:1 for every text role and control.
- Text size: the setting of the person scales every text role, never under the
  floor.
- Focus: a widget handed `State { focused: true }` draws its focus state;
  Field, Switch, Slider, Row and Dialog do today. Every control reached and
  shown by the keyboard is the open part of U5.
- Reduced motion: animations off lands every change at once.

## 10. Building a screen

Start from `docs/userland/design-system/building-an-app.md`: an app on the
skeleton gets the theme, the scale and the widgets, and draws into the
rects `Column` and the `rect` helpers hand out. Its proofs draw it at 4, 5
and 8 quarters in every scheme.
