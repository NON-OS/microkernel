# Package drive: design

## Layout

Every number is little-endian. Every region after the header starts on a
4096-byte boundary (`userland/nonos_pkg_drive/src/layout.rs`).

```text
  byte 0        header, 4096 bytes
  table_off     entry table: 8-byte head, 72-byte records, string pool
  groups_off    group list: one 32-byte BLAKE3 per group
  digests_off   chunk digests: group g at digests_off + g * 65536
  data_off      data: chunk c at data_off + c * 65536, the last one short
```

The header ([`userland/nonos_pkg_drive/src/header.rs:45-60`](../../../userland/nonos_pkg_drive/src/header.rs#L45-L60 "Header")):

| Bytes | Field |
|---|---|
| 0..8 | magic `NONOSPKD` |
| 8..12 | version, 1 |
| 12..16 | role: 1 packages, 2 models |
| 16..24 | chunk bytes (65536) and chunks per group (2048) |
| 24..88 | table_off, table_bytes, groups_off, groups, digests_off, data_off, data_bytes, image_bytes |
| 88..120 | BLAKE3 of the entry table |
| 120..152 | BLAKE3 of the group list |
| 152..184 | label, NUL-padded |
| 184..200 | domain `nonos.pkg-drive`, NUL-padded |
| 200..208 | serial |
| 208..256 | zero |
| 256..320 | ed25519 signature over bytes 0..256 |
| 320..3629 | ML-DSA-65 signature over bytes 0..256 |

`Header::parse` refuses a header whose magic, version, role, chunk size,
group size or domain differs, whose bytes 208..256 are not zero, or whose regions are
unaligned, out of order, overlapping, or do not end the image where the data
ends. The group count must be the one the size of the data gives.

## Signatures and the serial

`sig::verify` ([`userland/nonos_pkg_drive/src/sig.rs:34-44`](../../../userland/nonos_pkg_drive/src/sig.rs#L34-L44 "verify")) checks both signatures over bytes 0..256 against
the keys it is given, the trust anchor that signs capsules, and refuses the
header as `Signature` if either fails. The signed part holds the role, the
label, the serial, the domain and every root, so none of them can change
without both signatures. `sig::at_least` refuses a serial below the floor
the reader holds for the drive role as `Rollback`, so an older signed image
cannot replace a newer one. `pack::sign::sign` writes both signatures on the
host; `nonos-drive-pack` calls it when given both `--sign-*` seed files,
and writes the image unsigned otherwise.

## Parts

- [The digest tree, a checked read, the entry table and the writer](design-reads.md)
