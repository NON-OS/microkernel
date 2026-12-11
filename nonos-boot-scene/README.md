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

## How a frame is made

The mark stands still in its pose and the light moves over it, as in a
product film. So the mark is baked once for a frame size (`bake.rs`): a ray
per pixel, four at every pixel on an outline, keeping for each pixel the
surface record lighting needs (`light.rs`: where it reflects to, fresnel,
occlusion, key light and shadow, the inlay, its place across the face), its
coverage, and the glow its ray gathered. A frame (`frame.rs`) marches no
ray: it lights the baked records as the beat asks, draws the cipher field at
half size from a distance field atlas of the glyphs (`atlas.rs`), working
each character cell out once (`cell.rs`), and runs the lens passes on a
quarter size buffer. The opening slides the baked mark up into place.

## Cost

`cargo test --release --test frame_time -- --ignored --nocapture`, one core
of a 2.1 GHz Xeon, with hardware floating point:

| | bake, once | frame, p50 | frame, p99 |
|---|---|---|---|
| 1920x1080 | 1.96 s | 227 ms | 283 ms |
| 3840x2160 | 7.3 s | 827 ms | 909 ms |

A frame marched in full took 3.3 s at 1080p and 13 s at 4K. The loader
budget is 16 ms a frame at 1080p and no wall time added to the boot, on a
UEFI target whose floating point is in software. The steps from here: the
frame in fixed point and in vector lanes, the bake on an application
processor while the boot processor verifies, and the lens passes at an
eighth of the size.
