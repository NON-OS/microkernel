# nonos-apple-boot-object

The host tool that makes the Apple silicon boot object: the raw first stage
(`nonos-apple-stage1`) with a signed, attested aarch64 release kernel
appended where the stage looks for one. Before it appends the kernel it
checks it with the code of the stage (`admitted.rs`, `carry.rs` and their
neighbours, mounted from the source of the stage in `src/lib.rs`) against the
same public keys and rollback floor. Then it reads the result back. It
handles public material only.

```
nonos-apple-boot-object --stage-raw <boot.bin> --stage-elf <elf> \
    --kernel <kernel_attested.bin> --ed25519-pub <file> \
    --mldsa65-pub <file> --attest-root <file> --floor <n> --output <file>
```

Every flag is required. `--stage-elf` is the ELF of the stage, read for the
symbols that say where the kernel goes (`src/elf_symbol.rs`). The make target
`nonos-mk-apple-boot-object` (`mk/20-build.mk`) runs it with the release
public keys and the enrolled attestation root.

## Build and test

```
cd tools/nonos-apple-boot-object
cargo build --release
cargo test
```

`tests/carry.rs` (7 tests) composes boot objects from the fixtures in
`tests/fixture` and checks that a good kernel is carried and each damaged one
is refused. The CI lane is `tools/nonos-apple-boot-object`
(`tools/nix/test-lanes.json`). Fuzzing is in [fuzz/](fuzz/README.md).

## Limits

It never signs anything: the kernel arrives signed and attested. A key or
root it is given is only compared against, so a wrong one ends in a refusal,
never in a boot object.

See [docs/apple/release-signing.md](../../docs/apple/release-signing.md) for
where it sits in the release, and [docs/apple](../../docs/apple/) for the stage.
