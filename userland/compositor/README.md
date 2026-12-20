# compositor

## Role

`compositor` is the userland window compositor. It owns the scene
(one layer per client process), damage tracking, the frame loop, the
software blitter and the client of the display wire (NVGP v1,
PLAN-coverage section 12). Every pixel a window shows goes through this
capsule. It presents through the first display driver in the kernel
list (`src/services/registry/displays.rs`) that answers, or, on any
other UEFI machine, through the framebuffer of the kernel blit
(`MkSurfacePresent`).

```text
windowing apps (terminal, calculator, desktop_shell, ...)
    |
    | scene_submit / damage_commit / cursor_update / scene_remove
    v
compositor (this capsule) <--- focus_set (raise) from wm only
    |
    | wire path:   display/ (CAPS, SURFACE, STATE, FLUSH, RETIRE)
    | GOP path:    MkSurfacePresent on its own registered surface
    v
a display driver (driver.bga0, driver.virtio_gpu0, ...) or the
firmware framebuffer --> display
```

The page is [Compositor](../../docs/using/desktop.md).

## Parts

- [The microkernel and interface contracts](docs/contracts.md)
- [Authority, privacy posture, the runtime lifecycle, the failure model and the implemented surface](docs/runtime.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

- No GPU 3D acceleration. The compositor is a 2D blitter.
- A hardware cursor only on a wire driver with HW_CURSOR; otherwise the
  cursor is drawn into each damaged rectangle.
- No compositing effects beyond alpha-blended copy.
- One display, number 0.
- A client can still submit the surface handle of another process as its own
  layer; the compositor does not check who shared it, and the kernel
  attach names no receiver (the fix is kernel-side,
  `mk_surface_share_to`).
- No op reads back pixels, a surface or a handle to a client; the screen
  pixels reach the surface of only a screen capture holder, with the band
  notice shown first (`privacy_tests`, `screenshot_tests`).
- The band of the capture indicator (top right, 44x16 canvas pixels) is drawn
  after every layer in every frame that touches it, so no surface covers it
  (`frame_pacer/indicator_band.rs`).
- INPUT_SUBSCRIBE no longer makes the sender the focused process: input is
  the input router to deliver, to the window the window manager focused.

## Verification

- `userland/compositor_proofs/` runs the real blitter, damage, scene,
  raise rule and protocol parser on the host.
- `userland/desktop_proofs/` drives one press through the compositor
  scene, the window manager and the input router together.
- `make nonos-mk-host-trust-verify` verifies
  the baked `compositor.manifest.bin` against the trust anchor.
