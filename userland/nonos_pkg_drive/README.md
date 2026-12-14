# nonos_pkg_drive

`nonos_pkg_drive` is the format, checks, reader, mount and host packer of the read-only package drive: a toolchain or a model set laid on a drive of its own, every 64 KiB chunk checked against a BLAKE3 tree whose root the header carries before a byte of it leaves the reader ([`lib.rs:17`](src/lib.rs#L17 "package")). `capsule_vfs` mounts it under `/pkg`, `capsule_tide` reads models from it, `tools/nonos-drive-pack` packs images, and the kernel builds it without signature code for its MkDriveProof walk (their `Cargo.toml`; row O-K12 in [os](../../docs/release/0.9.4/os.md)). The design and operations are in [package drive](../../docs/userland/package-drive/README.md); this page is the door to the crate.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Anchor["trust anchor keys"] -->|ed25519 and ML-DSA-65| Header["header 4096 B"]
    Header -->|BLAKE3 root| Table["entry table"]
    Header -->|BLAKE3 root| Groups["group list"]
    Groups -->|one per 2048 chunks| Digests["chunk digests"]
    Digests -->|one per chunk| Data["64 KiB chunks"]
    Data -->|flip or short read| Refused["Error"]
    class Anchor trusted
    class Header trusted
    class Table ring3
    class Groups ring3
    class Digests ring3
    class Data ring3
    class Refused refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How it works

- The header signed part (bytes 0..256) names the table and group list roots; both an ed25519 and an ML-DSA-65 signature are required, and a serial below the floor is refused ([`sig.rs:17`](src/sig.rs#L17 "ed25519")).
- Each digest is BLAKE3 in its own derive context, so a chunk digest never stands for a group or the table ([`digest.rs:17`](src/digest.rs#L17 "BLAKE3")).
- [`Drive::open`](src/reader/open.rs#L59 "open") checks header, group list and table whole before anything else; a group of digests is checked on first use, and up to [`GROUPS_KEPT`](src/reader/open.rs#L37 "GROUPS_KEPT") 64 are kept. A 42 GB model holds 10 KiB of group digests in memory ([`lib.rs:32`](src/lib.rs#L32 "model")).
- [`from_kept_header`](src/reader/open.rs#L70 "from_kept_header") opens from the header block the kernel verified at boot; sector 0 is not read again.
- The mount follows symbolic links inside the drive, at most [`HOPS`](src/mount/resolve.rs#L29 "HOPS") 8, refuses absolute targets, and never climbs past the drive root ([`resolve.rs:17`](src/mount/resolve.rs#L17 "symbolic")).
- [`FileProof`](src/proof.rs#L33 "FileProof") is the digest D the kernel attests for a file: path, drive serial, size, then one digest per 64 KiB piece of the file.

## What it holds

| Path | Holds |
|---|---|
| [`src/layout.rs`](src/layout.rs#L20 "MAGIC"), `header.rs`, `header/`, `header_geometry.rs` | magic `NONOSPKD`, fixed sizes, header parse and geometry |
| [`src/table.rs`](src/table.rs#L17 "table"), `table_check.rs`, `table_find.rs`, `entry.rs` | the entry table, its rules, lookup by path and SHA-256 |
| [`src/groups.rs`](src/groups.rs#L30 "Groups"), `digest.rs` | the digest tree |
| [`src/sig.rs`](src/sig.rs#L60 "verify_header") | header signatures and serial floor (feature `sig`, default) |
| [`src/reader/`](src/reader/mod.rs#L17 "reader") | open, `read_at` through a byte-bounded cache, `stream_at` with no cache |
| [`src/mount/`](src/mount/mod.rs#L17 "mounted") | handles, stat, seek, listing for the vfs |
| [`src/proof.rs`](src/proof.rs#L17 "proof") | the file proof digest |
| [`src/pack/`](src/pack/mod.rs#L17 "writer") | the host writer (feature `pack`); signing is a separate step with the caller keys |
| [`src/testing.rs`](src/testing.rs#L17 "testing") | throwaway anchor and in-memory device for tests (feature `testing`) |
| `tests/` | 10 files: round trip, refusals, groups, short reads, signatures, reader, kept header, mount, file proof, MkDriveProof walk |
| `fuzz/fuzz_targets/` | header, table, chunks, models and proof walk over any bytes |

## Run it

```
cargo test --manifest-path userland/nonos_pkg_drive/Cargo.toml --features testing
```

Run here on 2026-12-14 with `--features testing`: 32 tests passed, 0 failed. Without the feature only `tests/proof.rs` builds (3 tests), since the other nine test targets require `testing` (`Cargo.toml`).

## Limits

- Read-only: nothing in the reader or mount writes.
- MkDriveProof on a booted image is row O-K12, open; pip installing offline from the drive is row O-R5, open ([os-apps](../../docs/release/0.9.4/os-apps.md)).
- The fuzz targets were not run here.
