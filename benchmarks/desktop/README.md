# The desktop on one core

The desktop on the slowest machine it meets: one core and a plain
framebuffer (ramfb, no GPU). `one_core.py` boots the image with
`tools/nonos-drive` on that machine and runs
[`drag-trace.steps`](drag-trace.steps#L1 "The desktop on one core"):
Calculator opened, dragged by its title bar, made full screen and back,
and closed, with the compositor's frame trace turned on by its chord once
Calculator is open. Every frame the compositor hands out prints an
`[FTRACE]` row of its stages, ready, wake, damage, composite and flip
([`line.rs`](../../userland/compositor/src/frame_pacer/trace/line.rs#L42 "row")).
It writes one line:

    DESKTOP-ONE-CORE: PASS frames=<n> frame_ms=<p50>/<p99> slowest=<stage> <stage>_ms=<p50>/<p99> ...
    DESKTOP-ONE-CORE: FAIL <why>

`slowest` is the stage that took the most time over all the frames, the
one to cut first.

## Run it

```sh
make test-image
python3 benchmarks/desktop/one_core.py --image <the test image> --out target/desktop-one-core
```

Run it on the same machine before and after a change; the figures of two
machines do not compare.

The same stages on the host, through the compositor's own compose path
and no boot:

```sh
cd userland/compositor_proofs
cargo run --release --example frame_trace -- target/frame-trace 240
```

`test_one_core.py` holds the verdict on logs written in the test.

## Limits

- One run on one machine: it says how the desktop draws there, not a
  spread across runs.
- It times the compositor's share of a frame. What an app takes to draw
  its window is the app's own, and not in these rows.
- It is not a row of the test image: one core is a machine no other row
  shares, so it would cost a boot of its own.
- The pointer places are those of `drag-full.steps`, the cascade's place
  for Calculator at 1920x1080.
