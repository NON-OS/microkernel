# nonos-apple-boot-object fuzz

cargo-fuzz targets for [nonos-apple-boot-object](../README.md), each feeding
arbitrary bytes to the code that reads untrusted input:

- `boot_object`: composing a boot object from an arbitrary stage and kernel.
  A refusal is expected; a panic is a finding.
- `stage_elf`: reading the symbols of the stage from an arbitrary ELF.

```
cd tools/nonos-apple-boot-object/fuzz
cargo +nightly fuzz run boot_object
cargo +nightly fuzz run stage_elf
```

The targets build on a nightly toolchain with cargo-fuzz installed. They are
not part of the test lanes.
