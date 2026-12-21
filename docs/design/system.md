# The NØNOS design system

One system for every screen NØNOS draws: the desktop, its apps, the
installer, the City. It lives in the toolkit (`userland/toolkit`, its tokens in [design/mod.rs](../../userland/toolkit/src/design/mod.rs#L1 "mod")),
linked into every app; an app draws with its widgets and tokens and
names no colour, size or duration of its own. This page and its two
parts are the one specification of the system. Every value in them is
read from the code it names; when the two disagree, the code is right
and the page is the bug. The pages under `docs/userland/design-system/`
go deeper on each part.

## Parts

- [Principles, colour, type, and space and size](system-foundations.md)
- [Motion, icons, components, scaling, accessibility, and building a screen](system-components.md)
