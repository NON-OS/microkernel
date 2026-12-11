# nonos-boot-scene

The boot scene: the NØNOS Ø as a solid, drawn by a software ray marcher
into a framebuffer, with no GPU and no standard library. It is a library
with host tests; the loader does not draw it yet.

## What it draws

- The mark: the brand Ø (`nonos-brand-spec`) extruded to a slab with a fine
  rounded bevel, in black polished glass. It reflects a studio of softboxes
  overhead and to the left and a cyan strip behind, by a Schlick fresnel,
  and carries a hairline cyan inlay set in from its outline.
- The cipher field behind it: columns of hex on two planes, the near one in
  focus and the far one soft, drawn from vector strokes (`glyphs.rs`, the
  zero slashed as the brand Ø is). The columns settle into the bytes the
  loader checks (the `data` of a `Moment`: the kernel measurement and its
  signatures). Ahead of the decode front they churn.
- A soft cyan backlight, and after the frame is lit: bloom, a long
  anamorphic streak off the brightest light, light rays streaming from the
  backlight through the counters of the mark, a lens vignette and fine
  grain. Out of focus motes drift through the light.

## Beats

Each real stage of the loader is a `Beat`. At the firmware handoff the
lights come up as the mark rises into place. Each check (signature,
measurement, rollback, handoff) sends a lamp across the face, swells the
inlay and moves the decode front further across the field. When every check
has passed the sweep is longer and the swell brighter, and the field is
fully decoded. A refusal is a still, dark frame in the red token, with no
motes. Reduced motion is one still frame, however time passes.

## Tests

- Square root, sine, exponential and arc tangent hold to the standard
  library across their ranges.
- The sixteen hex glyphs each draw differently.
- The decode front only moves forward through the beats and ends fully
  decoded.
- A refusal is darker than a boot that passes; reduced motion draws the same
  frame twice and never moves the mark.
- Every keyframe draws.

```sh
cargo test --release
SCENE_SIZE=1920x1080 SCENE_SHOTS=/some/dir cargo test --release --test keyframes
```

## Cost

On the host a 1920x1080 frame takes about 3 s on one core. The loader
budget is 60 frames a second at 1080p; the step from here is a fixed point
march over the region around the mark at a fraction of the resolution, the
post passes on a smaller buffer, and a frame time benchmark.
