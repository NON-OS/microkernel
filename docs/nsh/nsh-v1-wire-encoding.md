# nsh/1 wire format: encoding, names and capability lists

This page gives the encoding rules of nsh/1, how names are written, and how capability lists are carried.

## Encoding rules

- Every integer in an nsh/1 body is little-endian. (The attestation
  document inside `HOST_PROOF` is big-endian; see [nonosatt-v6.md](nonosatt-v6.md).)
- Every body is read exactly. Bytes left after the last field are refused.
- A reserved field or flag that is not zero is refused.
- A length is judged against its cap before any byte it covers is read. A
  length over the cap is refused whether or not the bytes follow.
- A body is refused whole. No field of a refused body is used.

| Notation | Meaning |
|---|---|
| `u8`, `u16`, `u32`, `u64` | Unsigned integer, little-endian. |
| `i32` | Signed integer, little-endian, held as a Rust `i32` holds it. |
| `bytes8(min..max)` | A `u8` length, then that many bytes. |
| `bytes16(min..max)` | A `u16` length, then that many bytes. |
| `bytes32(min..max)` | A `u32` length, then that many bytes. |
| `HybridPublic` | Ed25519 public key (32), then ML-DSA-65 public key (1952): 1984 bytes. |
| `HybridSig` | Ed25519 signature (64), then ML-DSA-65 signature (3309): 3373 bytes. |
| key id | SHA-256 of a `HybridPublic`: 32 bytes. |
| key digest | SHA-512 of a `HybridPublic`: 64 bytes. |

A versioned body starts with a preamble: a 4-byte magic, a `u16` version
and two reserved zero bytes. A wrong magic and a wrong version are told
apart from a malformed body, but each is answered `PROTOCOL`.

Implemented in: `userland/nsh_wire/src/reader.rs`, `userland/nsh_wire/src/reader_fields.rs`, `userland/nsh_wire/src/keys.rs`.

## Names

| Name | Shape | Length |
|---|---|---|
| user | `[a-z][a-z0-9._-]*` | 1 to 32 |
| role | `[a-z][a-z0-9-]*` | 1 to 16 |
| host | Lowercase DNS name: labels of 1 to 63 of `[a-z0-9-]`, not starting or ending with `-`, joined by single dots, no final dot. | 1 to 253 |
| capability | `[A-Z][A-Za-z0-9]*` | 1 to 32 |

A name of another shape is refused.

Implemented in: `userland/nsh_wire/src/names.rs`.

## Capability lists

A capability list names kernel capabilities by name, never by bit number.

| Field | Size |
|---|---|
| version | `u8`, `CAP_LIST_VERSION` = `0x82`: version 2, high bit set |
| count | `u8`, 0 to 64 (`MAX_CAPS`, one per bit of the kernel mask) |
| each name | `bytes8(1..32)`, capability shape |

- Names are in strictly ascending byte order: no name twice, one encoding. Whether a list may be empty is set by the body that carries it.
- Version 1 had no version byte and a count of 0 to 48. A version 1 list is refused (`BodyVersion`); a version 1 reader refuses a version 2 list as a count over 48 (`Oversize`). A list is never cut to fit.
- A name the kernel lacks is refused where names map to bits (`userland/nsh_roles/src/cap_set.rs`).

Implemented in: `userland/nsh_wire/src/cap_names.rs`, `userland/nsh_wire/src/cap_names_write.rs`.
