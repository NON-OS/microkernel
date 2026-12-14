# Design

The one design system for every screen NONOS draws: the desktop, its apps, the installer and the
City. It lives in the toolkit, linked into every app, so an app draws with shared widgets and tokens
and names no colour, size or duration of its own; where this specification and the code disagree,
the code is right ([system](system.md)).

## Pages

| Page | What it holds |
|---|---|
| [The design system](system.md) | principles, colour roles, type, space and size, motion, icons, components, scaling (U2), accessibility (U5), building a screen |

## Where the values live

- **Colour roles.** One `Roles` set per scheme
  ([`roles.rs:7`](../../userland/toolkit/src/design/roles.rs#L7 "Roles")): ink, paper and high
  contrast ([`roles_set.rs:5`](../../userland/toolkit/src/design/roles_set.rs#L5 "INK"),
  [`HIGH_CONTRAST`](../../userland/toolkit/src/design/roles_set.rs#L43 "HIGH_CONTRAST")).
- **Theme choice.** The theme and high contrast the person picks select one theme for every app
  ([`theme_of`](../../userland/toolkit/src/theme/select.rs#L24 "theme_of")).

## Related

- [Design system pages](../userland/design-system/): colours, sizes, scaling, themes, widgets and
  building an app, in depth.
- [The City](../userland/city/): the desktop view of the work on a machine; its theme module is in
  the same toolkit ([`city_theme`](../../userland/toolkit/src/design/mod.rs#L1 "city_theme")).
- [Desktop records](../desktop/records.md): the frame time and latency figures the screens are
  held to.

## Limits

- Rows DS-1 (one design system in the toolkit) and DS-2 (three booted art directions, glacier
  chosen) are built; DS-3 to DS-8, among them sharp text at every panel size and 60 frames per
  second on every screen, are open ([design rows](../release/0.9.4/design.md)).
- No boot on a large panel has been made ([design system](../userland/design-system/README.md)).

## Check it yourself

```
grep -n 'pub const' userland/toolkit/src/design/roles_set.rs
cd userland/theme_proofs && cargo test
```
