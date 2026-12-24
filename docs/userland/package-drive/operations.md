# Package drive: operations

## Pack a drive

A toolchain, from the host Rust sysroot (the build line is in
[`nonos-drive-pack/README.md:26`](../../../tools/nonos-drive-pack/README.md#L26 "cargo")):

```
cargo build --release --manifest-path tools/nonos-drive-pack/Cargo.toml
tools/nonos-drive-pack/target/release/nonos-drive-pack \
    "$(rustc --print sysroot)" target/rust.img --label nightly-2026-01-16 --serial 1
```

Model files, each with its SHA-256
([`src/main.rs:69`](../../../tools/nonos-drive-pack/src/main.rs#L69 "--sha256")):

```
nonos-drive-pack models/ target/models.img --role models --sha256 --serial 1
```

`--add DEST=FILE` puts one more host file at DEST on the drive, with the
directories above it that the tree lacks; a DEST the tree already holds is
refused ([`src/add.rs:42`](../../../tools/nonos-drive-pack/src/add.rs#L42 "already")). The wheel of pip goes
at `python/wheels`, where CPython offline pip reads it
([`nonos_cpython/pip.conf:9`](../../../userland/nonos_cpython/pip.conf#L9 "find-links")):

```
nonos-drive-pack "$(rustc --print sysroot)" target/rust.img --serial 1 \
    --add python/wheels/pip-26.2.2-py3-none-any.whl=OUT/lib/python3.14/wheels/pip-26.2.2-py3-none-any.whl
```

On a machine with no packages drive, `cpython -m pip` says that no drive is
mounted at `/pkg` and exits with status 1
([`pip/__main__.py:9`](../../../userland/nonos_cpython/nopkg/pip/__main__.py#L9 "exit")). `tools/nonos-dev-image
--rust-drive` packs the musl-hosted Rust toolchain and pip wheel and signs
the drive with the throwaway anchor of the copy
([`tools/nonos_dev_image/cli.py:48`](../../../tools/nonos_dev_image/cli.py#L48 "throwaway"),
[`tools/nonos_dev_drive.py:48`](../../../tools/nonos_dev_drive.py#L48 "nonos_trust_anchor_ed25519")).

The toolchain tree comes from `tools/nonos_rust_musl` (`cd tools && python3
-m nonos_rust_musl OUT`): rustc, cargo and rust-std for
`x86_64-unknown-linux-musl` at the nightly `rust-toolchain.toml` pins, with
the loader of musl at `lib/ld-musl.so` and `libgcc_s.so.1` beside it, each
download held to its sha256 ([`nonos_rust_musl/pins.py:25`](../../../tools/nonos_rust_musl/pins.py#L25 "sha256")). Every program that names musl
loader is pointed at `/pkg/lib/ld-musl.so`, so the Linux personality runs it
from the drive (`/pkg` is the drive for a Linux program too, read-only,
[`nonos_rust_musl/__init__.py:20`](../../../tools/nonos_rust_musl/__init__.py#L20 "ld-musl"),
[`file/root.rs:84`](../../../userland/capsule_linux/src/linux/file/root.rs#L84 "is_pkg")).

The tool prints the entry count, data bytes, chunk count and image size
([`src/main.rs:100`](../../../tools/nonos-drive-pack/src/main.rs#L100 "println")).

## Boot with a drive

`nix run .#qemu` attaches a packages drive, a models drive, or both,
read-only, each on a virtio-blk device of its own
([`tools/nonos_qemu/options.py:78`](../../../tools/nonos_qemu/options.py#L78 "--package-drive"),
[`nonos_qemu/pkg_drive.py:52`](../../../tools/nonos_qemu/pkg_drive.py#L52 "virtio-blk-pci")):

```
nix run .#qemu -- --package-drive target/rust.img --model-drive target/models.img
```

An image whose header is not a package drive of that role is refused before
QEMU starts ([`nonos_qemu/pkg_drive.py:49`](../../../tools/nonos_qemu/pkg_drive.py#L49 "SystemExit")). A drive is a second storage
controller, and with no IOMMU in service the kernel lets only the boot disk
reach memory (`src/memory/iommu/no_iommu_rule.rs`), so a boot with a drive
runs behind the Intel IOMMU (`--lane iommu=intel`) unless another
`iommu=` lane is asked for. The kernel keeps a drive only
once its header verifies against the release anchor
([`data_drive/verify.rs:28`](../../../src/hardware/block_device/data_drive/verify.rs#L28 "signed_by_anchor")), so a
drive packed without the two `--sign-*` seed files, which `nonos-drive-pack`
then writes unsigned, is not mounted
([`src/main.rs:98`](../../../tools/nonos-drive-pack/src/main.rs#L98 "sign_image")).

## Test

```
cd userland/nonos_pkg_drive && cargo test --release --features testing
cd tools/nonos-drive-pack && cargo test --release
```

In a host run on 2026-12-21 the crate passed 32 tests with `testing` on, the
feature its test targets require ([`Cargo.toml:40`](../../../userland/nonos_pkg_drive/Cargo.toml#L40 "required-features")), and the tool passed 6. Among
them, the crate tests pack trees into memory and read them back through the
checks:

- every file reads back ([`tests/roundtrip.rs:43`](../../../userland/nonos_pkg_drive/tests/roundtrip.rs#L43 "every_file_reads_back_through_the_checks"));
- a flipped byte is refused where it lies ([`tests/roundtrip.rs:82`](../../../userland/nonos_pkg_drive/tests/roundtrip.rs#L82 "a_flipped_byte_is_refused_where_it_lies"));
- each invalid header field reports its cause ([`tests/roundtrip.rs:104`](../../../userland/nonos_pkg_drive/tests/roundtrip.rs#L104 "each_invalid_header_field_reports_the_cause"));
- the children of a directory are listed past a sibling that sorts between
  ([`tests/roundtrip.rs:59`](../../../userland/nonos_pkg_drive/tests/roundtrip.rs#L59 "a_directory_lists_its_children_alone_past_a_sibling_that_sorts_between"));
- a model is found by its SHA-256 ([`tests/roundtrip.rs:73`](../../../userland/nonos_pkg_drive/tests/roundtrip.rs#L73 "a_model_is_found_by_its_catalogue_digest"));
- the packer names each broken table rule ([`tests/refusals.rs:34`](../../../userland/nonos_pkg_drive/tests/refusals.rs#L34 "each_broken_rule_is_named"));
- an empty drive opens ([`tests/refusals.rs:52`](../../../userland/nonos_pkg_drive/tests/refusals.rs#L52 "an_empty_drive_packs_and_opens"));
- the chunk past a full group is checked in the next
  ([`tests/groups.rs:26`](../../../userland/nonos_pkg_drive/tests/groups.rs#L26 "the_chunk_past_a_full_group_is_checked_in_the_next")).

The tests of the tool pack a real tree with a link and a multi-chunk file
and read it back ([`tests/tree.rs:38`](../../../tools/nonos-drive-pack/tests/tree.rs#L38 "a_tree_packs_and_reads_back")), and refuse a
fifo ([`tests/tree.rs:81`](../../../tools/nonos-drive-pack/tests/tree.rs#L81 "a_device_or_fifo_is_refused")). Later tests
place an added file ([`tests/add.rs:44`](../../../tools/nonos-drive-pack/tests/add.rs#L44 "an_added_file_sits_under_made_directories"))
and check the signatures
([`tests/sign.rs:57`](../../../tools/nonos-drive-pack/tests/sign.rs#L57 "a_signed_header_verifies_against_the_anchors_keys")).
Both crates run in test lanes, the crate also in its `testing` feature lane,
which turns on `pack` ([`tools/nix/test-lanes.json`](../../../tools/nix/test-lanes.json),
[`nonos_pkg_drive/Cargo.toml:31`](../../../userland/nonos_pkg_drive/Cargo.toml#L31 "testing")).

## Figures

| Measure | Value | Source |
|---|---|---|
| Rust toolchain packed | 3545 entries, 1,893,494,604 data bytes, 28,893 chunks | nightly-2026-01-16 sysroot, e73b99fe0e, a 4-vCPU x86_64 build container |
| Image size | 1,894,907,724 bytes: 1.4 MB of table and digests over the data | same run |
| Pack time | 63 s, about 30 MB/s | same run; the portable code of BLAKE3, as the kernel builds it |
| Group list held for a 42 GB model | about 10 KiB | 32 bytes for every group of 2048 chunks of 64 KiB, 128 MiB ([`src/layout.rs:31`](../../../userland/nonos_pkg_drive/src/layout.rs#L31 "GROUP_CHUNKS")) |

A reader hashes at the same portable speed. A reader that keeps chunks it
has checked does not hash them again
([`reader/read.rs:30`](../../../userland/nonos_pkg_drive/src/reader/read.rs#L30 "read_at")), so the vfs mount
keeps checked chunks ([`pkg/mod.rs:39`](../../../userland/capsule_vfs/src/pkg/mod.rs#L39 "CACHE_BYTES")).
