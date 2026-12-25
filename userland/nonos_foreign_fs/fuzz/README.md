# nonos_foreign_fs fuzz

cargo-fuzz target for the readers and writers of external drives in
[nonos_foreign_fs](../README.md). It links the crate itself
([`Cargo.toml:33`](Cargo.toml#L33 "nonos_foreign_fs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`volumes`](fuzz_targets/volumes.rs#L42 "fuzz_target") | A test image with any bytes changed is read through its partition table and each partition, and mounted as each file system; its tree is walked and its files read, never a panic and never a read past its buffer. A run with the top bit of its first byte set also writes a file and makes and removes a directory ([`rounds.rs:93`](fuzz_targets/rounds.rs#L93 "write_all")); on an image left unchanged, the file must read back as written. | nightly ([list](../../../fuzz/targets.json)) |

The low seven bits of the first input byte pick one of nine images, the
same ones the host tests read; each five bytes after it set one byte of
the image (a 32-bit offset, wrapped, then the value). The images stay in
memory as loaded, and changed and written sectors sit in an overlay
beside them ([`images.rs:61`](fuzz_targets/images.rs#L61 "image")), so a
run copies no volume. A walk goes at most 3 directories deep, lists at
most 128 entries and reads at most 4 KiB of a file
([`rounds.rs:31-33`](fuzz_targets/rounds.rs#L31-L33 "DEPTH")).

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins;
libFuzzer runs with AddressSanitizer, and a crash input lands in
`artifacts/volumes/`.

```
cd userland/nonos_foreign_fs/fuzz
cargo +nightly-2026-01-16 fuzz run volumes
```

## Seeds and corpus

A corpus is committed: `corpus/volumes/` holds one input per image, once
read only and once writing (18 files), and as `hostile-*` the 34 drives
of `tests/hostile.rs` that are not cut short (`tests/common/hostile.rs`):
tables, boot regions, roots and folders that loop or are sized past the
drive, each with the checksum it broke sealed again. That test fails when
one is stale, and `NONOS_CORPUS=write` writes them. With them the corpus
reaches 3,804 edges where the 18 reached 3,713 (cargo-fuzz 0.13.2, one
pass of the corpus). `.gitignore` keeps any other corpus
out.

## Limits

- About 68 runs a second on one core (cargo-fuzz 0.13.2, 2026-12-20, a
  91 second run of 6,186 runs from the committed corpus): every run
  mounts and walks several volumes.
- NTFS is only read, as the crate only reads it. A change is one byte at a
  time, so a field is rewritten whole only by several changes.
