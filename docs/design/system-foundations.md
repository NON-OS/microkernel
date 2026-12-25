# The NØNOS design system: principles, colour, type and space

This page holds sections 1 to 4 of the design system: the principles, the
colour tokens, the type scale, and space and size.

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
`design/roles_set.rs`: [INK](../../userland/toolkit/src/design/roles_set.rs#L5 "INK"), [PAPER](../../userland/toolkit/src/design/roles_set.rs#L23 "PAPER"), [HIGH_CONTRAST](../../userland/toolkit/src/design/roles_set.rs#L43 "HIGH_CONTRAST")):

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

Themes: ten schemes ([theme/schemes/table.rs](../../userland/toolkit/src/theme/schemes/table.rs#L38 "SCHEMES")): Ink, Slate, Nord, Dracula,
Solarized Dark, Mono, Forest, Sunset, Paper, Light, plus high contrast. The
person picks one in Settings and every app follows it
([`userland/app_skeleton/src/runner/mod.rs:79`](../../userland/app_skeleton/src/runner/mod.rs#L79 "theme_follow")).

Signals, for a state a screen shows as data ([design/signal.rs](../../userland/toolkit/src/design/signal.rs#L71 "INK_SIGNALS"), [PAPER_SIGNALS](../../userland/toolkit/src/design/signal.rs#L72 "PAPER_SIGNALS")): one
colour each for healthy (the accent; `#006A70` in Paper), working (a magenta:
Ink `#FF5CE1`, Paper `#A31478`, high contrast `#FF99F0`), waiting (`warn`),
failing (`bad`) and idle (`text3`). The City, dashboards and job lists use
these and no others.

Enforced by `theme_proofs` (every ratio in the table on every
ground, every widget in every scheme, every signal on ground, surface and
raised) and by `scripts/check_ui_literals.py` ([check_ui_literals.py](../../scripts/check_ui_literals.py#L109 "def main")) and the static checks'
colour-literal baselines, which fail an app that writes an ARGB literal.

## 3. Type

| Role | Size (logical px) | Use |
|---|---|---|
| `TextRole::Body` | 17 | ordinary text |
| `TextRole::Title` | 21 | the title of a page or card |
| `TextRole::Headline` | 26 | the largest heading on a screen |

`design/text_role.rs` ([text_role.rs](../../userland/toolkit/src/design/text_role.rs#L35 "Body")). No text is drawn under its floor: 14 px for the
proportional face, 12 px for monospace (`font/ttf/readable.rs`,
[MIN_UI_PX](../../userland/toolkit/src/font/ttf/readable.rs#L25 "MIN_UI_PX"), [MIN_MONO_PX](../../userland/toolkit/src/font/ttf/readable.rs#L26 "MIN_MONO_PX")), before the text-size setting of the person and the
display scale. Text is measured with the TrueType metrics; a line too long
for its box is cut with `…`.

## 4. Space and size

One spacing scale, in logical pixels (`design/spacing.rs`,
`SPACE = [4, 8, 12, 16, 24, 32, 48, 64]`, [spacing.rs](../../userland/toolkit/src/design/spacing.rs#L43 "SPACE")); its first five steps are named
`xs sm md lg xl` (`SpacingScale::STEPS`, [STEPS](../../userland/toolkit/src/design/spacing.rs#L30 "STEPS")). Dense rows use the low end;
screens that ask for consent, money or a disk use the high end. No other
spacing number belongs in app code.

Fixed sizes (`design/size.rs`, [size.rs](../../userland/toolkit/src/design/size.rs#L25 "CONTROL_RADIUS") to [SWITCH_H](../../userland/toolkit/src/design/size.rs#L87 "SWITCH_H")): control height 36, row 44 (66 with a
note), card head 48 (74), navigation bar 38, tabs 32, pill 26, menu row
32, table row 32, switch 42 by 24, icon 18, control radius 8, card radius
12, the radius of a pill half its height. Widest: field 236, tooltip 320, toast
360, menu 320, dialog 440.
