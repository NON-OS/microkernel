# boot_slots_proofs

Host test crate for `MkBootSlots`, held from three sides: the kernel footer
reader against the parser of the bootloader, the slots against the enroll
tool tree, and the record of the kernel against the reader of libc. It compiles the
kernel `src/security/boot/slots/` files (`footer.rs`, `record.rs`,
`slot.rs`), the bootloader `image_format` parser and libc
`boot_slots/record.rs` through `#[path]`, unchanged, and links
`nonos-attest-path` and `nonos-boot-measure`. The boot slots feed the
anonymous device proof described in
[docs/security/checking-the-claims-attestation-proofs.md](../../docs/security/checking-the-claims-attestation-proofs.md).

## What the tests check

13 `#[test]` functions under `src/slots/`: the footer the kernel reads is the
one the bootloader parses, on signed files and on mutated ones
(`footer_tests.rs`, `footer_mutation_tests.rs`); each slot matches the
enrollment tree (`slot_tests.rs`); and libc reads the record of the kernel as the
kernel wrote it (`record_tests.rs`).

The kernel footer reader is mounted once, in `src/kernel_footer.rs`, which
the tests and the `kernel_footer` fuzz target under `fuzz/` both read. The
target holds the kernel reader to the bootloader parser on any file
(`fuzz/README.md`).

## Running

```sh
cd userland/boot_slots_proofs
cargo test --release
```

CI runs the tests and `cargo clippy --all-targets -- -D warnings` through
`nix flake check` (`tools/nix/checks.nix`).
