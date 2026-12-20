# compositor: wire, state, rules and release

This page gives the wire format, the state the compositor owns, its operating rules, and its release target, evidence and checklist.

## Wire format

20-byte header followed by a typed payload, all fields little-endian:
magic `0x4E43_4D50` ("NCMP"), version 1, op at offset 6, flags at 8,
request id at 12, payload length at 16. `parse` requires the length to
match the message exactly. Payloads are at most 256 bytes.

## State ownership

`Context` (`state/context.rs`) owns: gfx_port, resource_id, width,
height, stride, backing_len, backing_va, gop_mode, surface_handle,
first_scanout_done, scanout_error_reported, next_request_id, scene,
damage, focus, cursor, attach, scale, screen and wire (the driver on
the display wire: its name, pid, primary serial and CAPS' panel size).
The NVGP request id is the one shared static (`display/call.rs`). There is no other shared
static state. Per-window state is keyed by the pid of the caller.

## Operating rules

- No `panic!`, `unwrap`, `expect`, `todo!`, `unimplemented!`.
- Small files, one non-trivial function per file where it fits;
  `mod.rs` carries re-exports.

## Release target

x86_64-nonos-user. Cross-compiled with the kernel-pinned nightly
toolchain.

## Release evidence

`cargo check --features microkernel-core,nonos-production,nonos-capsule-compositor`
must compile clean. The `cd userland/compositor && cargo build --release --target ../x86_64-nonos-user.json` of the capsule
must produce a signed ELF whose SHA matches the embedded manifest
`nonos-data/trust/capsules/compositor.manifest.bin`.

## Release checklist

- [x] `Capsule.mk` with `CAPSULE_REQUIRED_CAPS = 0x7818`
- [x] Capability mask audited (6 required bits, Debug optional)
- [x] Kernel mirror at `src/userspace/capsule_compositor/`
- [x] Cert + manifest baked into `nonos-data/trust/capsules/`
- [x] Spawn wired through `src/userspace/init/spawn_plan/`
- [x] Virtio present path with a GOP fallback and live upgrade
- [x] Only the window manager raises (`OP_FOCUS_SET` answers E_PERM to others)
- [x] Host proofs in `userland/compositor_proofs/`
