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
    --mldsa65-pub <file> --attest-root <file> --floor <n> --output <file> \
    (--stage-trailer <file> --boot-record <file> | --no-evidence)
```

The first eight flags are required. `--stage-elf` is the ELF of the stage, read for the
symbols that say where the kernel goes (`src/elf_symbol.rs`) and where its
relocation table lies, for the measurement of the stage it prints
(`src/stage_measure.rs`). `--stage-trailer` and `--boot-record` go together, and are required unless
`--no-evidence` says the object is meant to go without (the kernel then stops
at its check of the stage):
the trailer `nonos-stark-enroll apple-stage1` wrote for that measurement and
the boot-root record signed for its root, appended after the kernel as the
stage reads them (`src/evidence.rs`,
`nonos-apple-stage1/src/carry_evidence.rs`); neither is checked here. The make target
`nonos-mk-apple-boot-object` (`mk/20-build.mk`) runs it with the release
public keys and the enrolled attestation root.

## Build and test

```
cd tools/nonos-apple-boot-object
cargo build --release
cargo test
```

`tests/evidence.rs` (4 tests) appends and reads back the evidence blocks.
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
