# Colour literals outside the design system

The NØNOS design system (`userland/toolkit/src/design`) holds the one colour
system: the Ink, Paper and high-contrast roles, built from the Ink of the logo
`#0A0B0D` and NØNOS Cyan `#66FFFF`. The apps it covers take their colours
from it. Each `design-colour-literals-<app>.txt` holds that app count of
eight-digit hex literals under `src/`, as the static gate measures it:

```
grep -rnoE '0x[0-9A-Fa-f]{2}_?[0-9A-Fa-f]{2}_?[0-9A-Fa-f]{2}_?[0-9A-Fa-f]{2}\b' userland/<app>/src --include='*.rs' | wc -l
```

That is how an ARGB colour is written. The count also takes in an
eight-digit constant that is not a colour, such as a window id, so it is an
upper bound on the colours, not the colours themselves.

A count may only fall. When an app moves a colour onto a design role, lower
its baseline in the same change. A colour that names a thing drawn in the
world rather than the interface is not a design role. The City legend and
numbers take such colours from the palette of the renderer
(`nonos_city::render::palette` and `material`), so a swatch is the colour the
city is drawn in and cannot drift from it. The count of the City is now 2, and
neither is a colour: an alpha mask and the magic number of the manifest.

Baselines when the check was added : setup wizard 5,
desktop shell 27, terminal 88, City 13.
