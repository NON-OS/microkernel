# capsule_clipboard: release

This page covers the release target, the release evidence, the release
checklist, explicit non-goals today, and verification.

## Release target

x86_64-nonos-user. Cross-compiled with the kernel-pinned nightly
toolchain under `userland/x86_64-nonos-user.json`. `aarch64-nonos-user`
and `riscv64-nonos-user` are architecture-ready but not yet validated
for this capsule.

## Release evidence

The kernel `cargo check --features microkernel-core,nonos-production,nonos-capsule-clipboard`
must compile clean. The `cd userland/capsule_clipboard && cargo build --release --target ../x86_64-nonos-user.json` of the capsule
must produce a signed ELF whose SHA matches the embedded manifest
`nonos-data/trust/capsules/clipboard.manifest.bin`.

## Release checklist

- [x] Every file ≤ 75 LOC (max is 60)
- [x] 15-line license header on every file
- [x] No inline comments past the license header
- [x] `Capsule.mk` with `CAPSULE_REQUIRED_CAPS`, slug, handle, endpoints
- [x] Capability mask audited (`0x18` = IPC + Memory, no
  Debug, no Network, no FileSystem)
- [x] Kernel mirror at `src/userspace/capsule_clipboard/`
- [x] Cert + manifest baked into `nonos-data/trust/capsules/`
- [x] Spawn wired through `src/userspace/init/spawn_plan/`
- [x] Idle-timeout privacy auto-clear (10 min, fixed)
- [x] the bytes of every entry wiped when it goes (evicted, replaced, cleared
  or expired)
- [x] Bounded depth + bounded total bytes (no unbounded growth)
- [x] Typed errno surface (no silent failures)
- [x] No `try_into().unwrap()` in decode path (replaced with explicit
  bounds-checked LE decoders)
- [ ] QEMU spawn-verify with `OP_HEALTHCHECK` reply on serial
  (blocked by the OVMF ExitBootServices `#PF` boot escalation)

## Explicit non-goals today

- No persistence across capsule restart. Intentional: it matches the
  EPHEMERAL posture. A "remember after reboot" pin would require an
  explicit user authorization flow and an encrypted-at-rest backing
  store; deferred.
- No multi-user separation. The capsule serves whatever caller can
  reach its port, and the entries are those of the person, served to whichever
  app they are working in (see who is served, in [the contracts](contract.md)).
- No content sanitization. Bytes go in and come back unchanged; the
  caller is responsible for character-set handling.
- No drag-and-drop. That belongs in the compositor + toolkit layer,
  not in this service.

## Verification

- `nonos-ci/run-static-checks.sh` clean (per-capsule one-function-per-file
  enforcement, capability mask, README contract sections).
- `userland/clipboard_proofs` runs the real protocol, router, handlers
  and entries on the host.
- `make nonos-mk-host-trust-verify` verifies
  the baked `clipboard.manifest.bin` against the trust anchor.
- Kernel cargo check matrix passes with `nonos-capsule-clipboard` on
  top of `microkernel-core,nonos-production`.
