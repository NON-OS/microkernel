# nonos-brand-spec

The NØNOS brand as data, one source for the loader screens, first-boot
setup, the installer and the desktop. It has no dependencies, no allocation
and no floating point, so the UEFI loader and every capsule build it as it
is.

- `palette`: the tokens on dark grounds (ground, surface, raised, rule,
  hilite, text at three strengths, NØNOS Cyan, amber for a missing check,
  red for a refusal) and a high contrast set. The loader palette
  (`nonos-bootloader/src/display/ink/palette.rs`) and the setup and
  installer palette (`userland/capsule_install/brand/src/palette.rs`)
  re-export these values under their own names.
- `grid`: the spacing unit, 8 logical pixels on a capsule canvas scaled by
  its short side, and a third of the body size on the loader framebuffer.
- `type_ramp`: Geist for text, JetBrains Mono for labels, sizes stepping by
  1.2 from a 17 pixel body.
- `motion`: the Settle (cubic ease-out) and Leave (cubic ease-in) curves in
  1024ths, as the toolkit animations count, and the durations: 150 ms for a
  control, 200 ms for a step, 250 ms for a panel, 400 ms for the confirmation
  once every check passes.
- `logo` and `path`: the official mark, the slashed zero knocked out of a
  rounded tile, as the brand kit path itself
  (`nonos-bootloader/assets/brand/nonos-mark-cyan.svg`), parsed and filled
  even-odd with four sub-rows a pixel and the exact span coverage, so it is
  the kit mark at every size; the tile and the zero fill apart;
- `mark`: an approximation of the zero as an ellipse and a bar, for the 3D
  boot scene, which extrudes it; screens draw `logo`, an elliptical ring and a flat ended
  slash in a 1024 unit box, shaded by a signed distance computed in fixed
  point, so it is sharp at every size; the same distance gives its glow.
- `contrast`: the WCAG 2 contrast ratio in fixed point.

The tests hold every text and status token at 4.5:1 or more on every ground
and the high contrast set at 7:1, the curves monotonic from 0 to 1024 with
Settle above linear and Leave below, every transition between 150 and
250 ms, and the mark symmetric through its centre, the same share of its box
at every size, shaded at its edges and glowing outward.

```sh
cargo test --release
BRAND_SHOTS=/some/dir cargo test --release     # also writes the mark as PGM
```
