# vmware_svga_proofs

Host proofs for the SVGA II display driver ([capsule_driver_vmware_svga](../capsule_driver_vmware_svga/README.md)). The driver files are the shipping source, mounted by path; only the port pair under `regs` is replaced by a model of the adapter, and the display pool by `pool`; the wire server is the shared `nonos_gfx_serve`, driven as the compositor drives it ([`lib.rs`](src/lib.rs#L17 "display")). The proofs run from the version handshake to the host redrawing a frame, with broker maps on host memory through the [shim](libc_shim/README.md). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_vmware_svga` (9 files) | [`userland/vmware_svga_proofs/src/lib.rs:25`](src/lib.rs#L25 "constants"), [`userland/vmware_svga_proofs/src/lib.rs:27`](src/lib.rs#L27 "discover"), [`userland/vmware_svga_proofs/src/lib.rs:29`](src/lib.rs#L29 "display") and 6 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "display") | Mounts the driver files and declares model, bench, pool and tests |
| [`mod.rs`](src/model/mod.rs#L17 "registers"), [`svga.rs`](src/model/svga.rs#L17 "adapter"), [`regs.rs`](src/model/regs.rs#L17 "registers"), [`thread.rs`](src/model/thread.rs#L17 "adapter") | The adapter: registers numbered as `svga_reg.h` and answered as QEMU `vmware_vga` does, one adapter per test thread |
| [`fifo.rs`](src/model/fifo.rs#L17 "command") | The FIFO run on SYNC as QEMU runs it, every UPDATE recorded |
| [`mod.rs`](src/regs/mod.rs#L17 "register"), [`port.rs`](src/regs/port.rs#L17 "answered") | The driver register code over the model index and value ports |
| [`bench.rs`](src/bench.rs#L17 "adapter"), [`pool.rs`](src/pool.rs#L17 "registry") | FIFO and VRAM on host memory as the BARs the broker maps; a display pool and registry on host memory |
| [`ask.rs`](src/tests/ask.rs#L17 "compositor"), [`util.rs`](src/tests/util.rs#L17 "brought") | The wire as the compositor speaks it, and a driver brought up on a bench |

## What it proves

- [`bring_up.rs`](src/tests/bring_up.rs#L17 "adapter") (3 tests): version 2 agreed, the FIFO laid out as Linux lays it, the firmware mode kept, the device line pitch respected, the framebuffer mapped for as much as VRAM holds
- [`caps_modes.rs`](src/tests/caps_modes.rs#L17 "driver"), [`pure.rs`](src/tests/pure.rs#L17 "arithmetic") (4 tests): CAPS and MODES as the driver reports them; ring arithmetic and mode choice
- [`mode_set.rs`](src/tests/mode_set.rs#L17 "MODE_SET") (3 tests): a mode VRAM holds is set whole; one it does not hold is refused before a register is written; a padded pitch past the mapping restores the old mode
- [`frames.rs`](src/tests/frames.rs#L17 "framebuffer"), [`redraw.rs`](src/tests/redraw.rs#L17 "rectangles") (5 tests): a flushed rectangle is copied at the device pitch and exactly it is redrawn, the FIFO wraps under a long session, a rectangle outside the primary is refused before anything moves
- [`fifo_push.rs`](src/tests/fifo_push.rs#L2 "NEXT_CMD"), [`frames_stall.rs`](src/tests/frames_stall.rs#L17 "reading") (3 tests): a `NEXT_CMD` out of the ring or unaligned is an error, never a write past the FIFO; a host that stops reading costs one refused flush, not a hang
- [`refusals.rs`](src/tests/refusals.rs#L17 "Adapters"), [`state.rs`](src/tests/state.rs#L17 "STATE") (4 tests): a failing adapter leaves an error naming the step, the firmware mode written back, and every map, port grant and claim returned in order; STATE after a guest reset
- [`vbox.rs`](src/tests/vbox.rs#L17 "VirtualBox") (3 tests): VirtualBox VBoxSVGA under 80ee:beef with its BAR layout is driven; VBoxVGA with no SVGA ports is left alone

## Run it

```sh
cargo test --manifest-path userland/vmware_svga_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 25 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The adapter is a model of QEMU; no test here runs under VMware, QEMU or VirtualBox.
- The driver has one output and no hardware cursor, SVGA3D, GMR or screen objects (its README lists them), so none of those is proved; `CURSOR` answers ENOSYS.
