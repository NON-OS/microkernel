# The NØNOS design system: motion, icons, components and screens

This page holds sections 5 to 10 of the design system: motion, icons,
components, scaling, accessibility, and how a screen is built from them.

## 5. Motion

Three durations (`design/motion.rs`): a hover or press answers in 90 ms
([QUICK_MS](../../userland/toolkit/src/design/motion.rs#L6 "QUICK_MS")), a menu, toast or popover arrives in 180 ms ([SETTLE_MS](../../userland/toolkit/src/design/motion.rs#L7 "SETTLE_MS")), a
window, or the Launchpad of a `desktop-dock` build (no image), moves in 260 ms
([MOVE_MS](../../userland/toolkit/src/design/motion.rs#L8 "MOVE_MS")); anything leaving takes two thirds of its arrival ([leave_ms](../../userland/toolkit/src/design/motion.rs#L11 "leave_ms")). Motion only explains a change of
state. With animations off, everything lands at its end at once
([animation::enabled](../../userland/toolkit/src/animation/enabled.rs#L37 "enabled")). In the City nothing moves unless a record moves it.

## 6. Icons

94 icons as masks (`icons/all.rs`, [IconId::ALL](../../userland/toolkit/src/icons/all.rs#L20 "ALL"); drawn by `icons/draw.rs`), drawn at any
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
  Tonal; [kind.rs](../../userland/toolkit/src/widgets/button/kind.rs#L27 "Primary")), `IconButton`, `Switch`, `Checkbox`, `Radio`, `Slider`, `Field`.
- Navigation and lists: `NavItem`, `Tabs`, `Menu`, `Table`, `Scrolled`,
  `Scrollbar`.
- Feedback: `Pill` (with a status dot), `Progress`, `Toast`, `Tooltip`,
  `Dialog`.

## 8. Scaling (U2)

Each process draws at one display scale, in quarters of a pixel
(`design/scale.rs`; 4 is 1x, 8 is 2x), set by the app skeleton from the
display ([app_skeleton/src/runner/chrome.rs](../../userland/app_skeleton/src/runner/chrome.rs#L35 "scale_rule"), rule in
[scale_rule.rs](../../userland/capsule_install/brand/src/scale_rule.rs#L23 "quarters_for")): by the display shorter side,
2x from 2160 rows, 1.5x from 1440, 1.25x from 1000, else 1x. Every logical
size goes through `scale().px` ([px](../../userland/toolkit/src/design/scale.rs#L43 "px")), every type size through `scale().font` ([font](../../userland/toolkit/src/design/scale.rs#L59 "font")),
hairlines through `scale().hair` (never under 1 px, [hair](../../userland/toolkit/src/design/scale.rs#L48 "hair")).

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
