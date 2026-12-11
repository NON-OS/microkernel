# Package drive: operations

## Pack a drive

A toolchain, from the Rust of the host sysroot:

```
cargo build --release --manifest-path tools/nonos-drive-pack/Cargo.toml
tools/nonos-drive-pack/target/release/nonos-drive-pack \
    "$(rustc --print sysroot)" target/rust.img --label nightly-2026-01-16 --serial 1
```

Model files, each with its SHA-256:

```
nonos-drive-pack models/ target/models.img --role models --sha256 --serial 1
```

`--add DEST=FILE` puts one more host file at DEST on the drive, with the
directories above it that the tree lacks; a DEST the tree already holds is
refused. the wheel of pip goes at `python/wheels`, where CPython offline pip
reads it (`/pkg/python/wheels`, `userland/nonos_cpython/pip.conf`):

```
nonos-drive-pack "$(rustc --print sysroot)" target/rust.img --serial 1 \
    --add python/wheels/pip-26.2.2-py3-none-any.whl=OUT/lib/python3.14/wheels/pip-26.2.2-py3-none-any.whl
```

On a machine with no packages drive, `cpython -m pip` says that no drive is
mounted at `/pkg` and exits with status 1. `tools/nonos-dev-image
--rust-drive` packs the musl-hosted Rust toolchain and pip wheel and signs
the drive with the throwaway anchor of the copy.

The toolchain tree comes from `tools/nonos_rust_musl` (`cd tools && python3
-m nonos_rust_musl OUT`): rustc, cargo and rust-std for
`x86_64-unknown-linux-musl` at the nightly `rust-toolchain.toml` pins, with
the loader of musl at `lib/ld-musl.so` and `libgcc_s.so.1` beside it, each
download held to its sha256 (`pins.py`). Every program that names musl
loader is pointed at `/pkg/lib/ld-musl.so`, so the Linux personality runs it
from the drive (`/pkg` is the drive for a Linux program too, read-only).

The tool prints the entry count, data bytes, chunk count and image size.

## Boot with a drive

`nix run .#qemu` attaches a packages drive, a models drive, or both,
read-only, each on a virtio-blk device of its own:

```
nix run .#qemu -- --package-drive target/rust.img --model-drive target/models.img
```

An image whose header is not a package drive of that role is refused before
QEMU starts (`tools/nonos_qemu/pkg_drive.py`). A drive is a second storage
controller, and with no IOMMU in service the kernel lets only the boot disk
reach memory (`src/memory/iommu/no_iommu_rule.rs`), so a boot with a drive
runs behind the Intel IOMMU (`--lane iommu=intel`) unless another
`iommu=` lane is asked for. The kernel keeps a drive only
once its header verifies against the release anchor, so a drive packed
unsigned, as `nonos-drive-pack` writes it, is not mounted.

## Test

```
cd userland/nonos_pkg_drive && cargo test --release --features pack
cd tools/nonos-drive-pack && cargo test --release
```

The crate tests (8) pack trees into memory and read them back through the
checks:

- every file reads back;
- a flipped byte in the data, a chunk digest, the group list or the table is
  refused as `Digest`;
- a header out of shape is refused;
- the children of a directory are listed past a sibling that sorts between;
- a model is found by its SHA-256;
- the packer refuses each broken table rule;
- an empty drive opens;
- a drive of 2049 chunks checks its last chunk in a second group.

The tests of the tool (2) pack a real tree with a link and a multi-chunk file
and read it back, and refuse a fifo. Both crates run in test lanes; the
the tests of the crate run in its `pack` feature lane
(`tools/nix/test-lanes.json`).

## Figures

| Measure | Value | Source |
|---|---|---|
| Rust toolchain packed | 3545 entries, 1,893,494,604 data bytes, 28,893 chunks | nightly-2026-01-16 sysroot, e73b99fe0e, a 4-vCPU x86_64 build container |
| Image size | 1,894,907,724 bytes: 1.4 MB of table and digests over the data | same run |
| Pack time | 63 s, about 30 MB/s | same run; the portable code of BLAKE3, as the kernel builds it |
| Group list held for a 42 GB model | 10 KiB | 32 bytes for every 128 MiB |

A reader hashes at the same portable speed. A reader that keeps chunks it has
checked does not hash them again, so the vfs mount, which is not built yet,
keeps checked chunks.
