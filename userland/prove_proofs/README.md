# prove_proofs

Host tests for `nonos.prove` (`userland/capsule_prove`). The pure half of the capsule,
`src/assemble/`, is mounted by `#[path]` with the boot-slot encoders of the kernel
from `src/security/boot/slots` and the libc readers it uses (`boot_slots`,
`enroll`, `heap/span`). The records are built the enroll tool way and the
registry by `nonos-device-attest` `Registry`, so a layout one side writes and
the other does not read fails here. 30 tests.

Run with `cargo test --release` from this directory. `nix flake check` runs
the same as `proofs-prove_proofs`, with overflow checks on and clippy. See [the device proof page](../../docs/security/checking-the-claims-attestation-proofs.md)
and [the proofs page](../../docs/overview/proving-the-kernel.md).
