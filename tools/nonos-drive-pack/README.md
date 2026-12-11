# nonos-drive-pack

The host tool that packs a directory into a NONOS package drive image, the
format `userland/nonos_pkg_drive` reads. It runs on the build machine and is
never part of the image.

```
nonos-drive-pack DIR OUT --serial N [--role packages|models] [--label TEXT] \
    [--sha256] [--add DEST=FILE]... [--sign-ed25519 SEED --sign-mldsa65 SEED]
```

- Every file, directory and symbolic link under `DIR` goes in by its path
  from `DIR`. A link is kept as a link, never followed. A device, socket or
  fifo is refused (`src/walk.rs`).
- `--serial` must be above every earlier image of the drive: a reader
  refuses one below the floor it holds.
- `--sha256` records the SHA-256 of each file, which a models drive needs.
- `--add DEST=FILE` puts one more host file at `DEST` (`src/add.rs`).
- With both `--sign-*` seed files, in the format nonos-sign writes, the
  header is signed with Ed25519 and ML-DSA-65 (`src/sign.rs`). Without them
  the image is unsigned.

## Build and test

```
cargo build --release --manifest-path tools/nonos-drive-pack/Cargo.toml
cargo test --manifest-path tools/nonos-drive-pack/Cargo.toml
```

`tests/tree.rs`, `tests/add.rs` and `tests/sign.rs` (2 tests each) pack a
tree, read it back with `nonos_pkg_drive` reader and check the signatures. The
CI lane is `tools/nonos-drive-pack`.

## Limits

The development image signs its toolchain drive with its own copy
throwaway anchor. A release drive is signed only in the release ceremony,
never by this tool on a build machine.

See [docs/userland/package-drive](../../docs/userland/package-drive/) for the
format and [operations.md](../../docs/userland/package-drive/operations.md)
for worked commands.
