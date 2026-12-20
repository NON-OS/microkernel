# capsule_ramfs: release and verification

This page covers the release target, the release evidence and checklist, and how the capsule is verified.

## Release target

The finished ramfs capsule has bounded memory accounting, deterministic handle
lifetime, complete error mapping, validation coverage for create/read/write/truncate,
and clear teardown semantics. It remains volatile by design and never becomes
a disk filesystem.

## Release evidence

Release evidence is the ramfs validation check covering create, read, write,
truncate, invalid handle, and teardown with no kernel-resident file state.

## Release checklist

- Validation covers create/read/write/truncate/delete or equivalent flows.
- Invalid-handle and malformed-request errors are covered.
- Memory bounds are documented and enforced.
- Kernel has no ramfs byte store.

## Verification

- Build: `make -B nonos-mk-ramfs`; sign: `nonos-mk-ramfs-sign`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Host proofs: `userland/fs_proofs` (`userland/fs_proofs/src/ramfs/tests_handles.rs` holds the per-caller share and
  the closing of ended callers' handles on the real table; `tests_limits.rs` the size
  bounds; `tests_wire.rs` the request decode).
- Architecture check: filesystem mutation logic must stay in userland.
