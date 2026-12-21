# nsh/1 wire format: encoding, names and capability lists

This page gives the encoding rules of nsh/1, how names are written, and how capability lists are carried.

## Encoding rules

- Every integer in an nsh/1 body is little-endian ([`userland/nsh_wire/src/reader_fields.rs:17`](../../userland/nsh_wire/src/reader_fields.rs#L17 "little")). (The attestation
  document inside `HOST_PROOF` is big-endian; see [nonosatt-v6.md](nonosatt-v6.md).)
- Every body is read exactly. Bytes left after the last field are refused ([`reader.rs:72-73`](../../userland/nsh_wire/src/reader.rs#L72-L73 "Trailing")).
- A reserved field or flag that is not zero is refused ([`reader.rs:48-49`](../../userland/nsh_wire/src/reader.rs#L48-L49 "Reserved")).
- A length is judged against its cap before any byte it covers is read. A
  length over the cap is refused whether or not the bytes follow ([`reader_fields.rs:58-65`](../../userland/nsh_wire/src/reader_fields.rs#L58-L65 "Oversize")).
- A body is refused whole: a parser hands back its fields only once the
  whole body has read (for example [`grant/parse.rs:50-51`](../../userland/nsh_wire/src/grant/parse.rs#L50-L51 "finish")).

| Notation | Meaning |
|---|---|
| `u8`, `u16`, `u32`, `u64` | Unsigned integer, little-endian ([`reader_fields.rs:27-36`](../../userland/nsh_wire/src/reader_fields.rs#L27-L36 "from_le_bytes")). |
| `i32` | Signed integer, little-endian, held as a Rust `i32` holds it ([`record/body.rs:60`](../../userland/nsh_wire/src/record/body.rs#L60 "from_le_bytes")). |
| `bytes8(min..max)` | A `u8` length, then that many bytes ([`reader_fields.rs:39-42`](../../userland/nsh_wire/src/reader_fields.rs#L39-L42 "bytes8")). |
| `bytes16(min..max)` | A `u16` length, then that many bytes ([`reader_fields.rs:45-48`](../../userland/nsh_wire/src/reader_fields.rs#L45-L48 "bytes16")). |
| `bytes32(min..max)` | A `u32` length, then that many bytes ([`reader_fields.rs:51-54`](../../userland/nsh_wire/src/reader_fields.rs#L51-L54 "bytes32")). |
| `HybridPublic` | Ed25519 public key (32), then ML-DSA-65 public key (1952): 1984 bytes ([`keys.rs:23-27`](../../userland/nsh_wire/src/keys.rs#L23-L27 "ED_PUBLIC_LEN")). |
| `HybridSig` | Ed25519 signature (64), then ML-DSA-65 signature (3309): 3373 bytes ([`keys.rs:24-28`](../../userland/nsh_wire/src/keys.rs#L24-L28 "ED_SIG_LEN")). |
| key id | SHA-256 of a `HybridPublic`: 32 bytes ([`keys.rs:30`](../../userland/nsh_wire/src/keys.rs#L30 "KEY_ID_LEN"), [`nsh_roles/src/hybrid.rs:42-46`](../../userland/nsh_roles/src/hybrid.rs#L42-L46 "key_id")). |
| key digest | SHA-512 of a `HybridPublic`: 64 bytes ([`nsh_crypto/src/challenge.rs:33-37`](../../userland/nsh_crypto/src/challenge.rs#L33-L37 "key_digest")). |

A versioned body starts with a preamble: a 4-byte magic, a `u16` version
and two reserved zero bytes ([`reader.rs:54-62`](../../userland/nsh_wire/src/reader.rs#L54-L62 "preamble")). A wrong magic and a wrong version are told
apart from a malformed body, but each is answered `PROTOCOL` ([`error.rs:56-57`](../../userland/nsh_wire/src/error.rs#L56-L57 "Protocol")).

Implemented in: [`userland/nsh_wire/src/reader.rs:23`](../../userland/nsh_wire/src/reader.rs#L23 "Reader"), [`userland/nsh_wire/src/reader_fields.rs:21`](../../userland/nsh_wire/src/reader_fields.rs#L21 "Reader"), [`userland/nsh_wire/src/keys.rs:35`](../../userland/nsh_wire/src/keys.rs#L35 "HybridPublic").

## Names

| Name | Shape | Length |
|---|---|---|
| user | `[a-z][a-z0-9._-]*` ([`names.rs:44-47`](../../userland/nsh_wire/src/names.rs#L44-L47 "user")) | 1 to 32 |
| role | `[a-z][a-z0-9-]*` ([`names.rs:50-53`](../../userland/nsh_wire/src/names.rs#L50-L53 "role")) | 1 to 16 |
| host | Lowercase DNS name: labels of 1 to 63 of `[a-z0-9-]`, not starting or ending with `-`, joined by single dots, no final dot ([`names.rs:57-66`](../../userland/nsh_wire/src/names.rs#L57-L66 "host")). | 1 to 253 |
| capability | `[A-Z][A-Za-z0-9]*` ([`names.rs:36-41`](../../userland/nsh_wire/src/names.rs#L36-L41 "cap")) | 1 to 32 ([`cap_names.rs:31`](../../userland/nsh_wire/src/cap_names.rs#L31 "MAX_CAP_NAME")) |

A name of another shape is refused ([`names.rs:28-30`](../../userland/nsh_wire/src/names.rs#L28-L30 "shaped")).

Implemented in: [`userland/nsh_wire/src/names.rs:23`](../../userland/nsh_wire/src/names.rs#L23 "MAX_USER").

## Capability lists

A capability list names kernel capabilities by name, never by bit number
([`cap_names.rs:20-23`](../../userland/nsh_wire/src/cap_names.rs#L20-L23 "Names")).

| Field | Size |
|---|---|
| version | `u8`, `CAP_LIST_VERSION` = `0x82`: version 2, high bit set ([`cap_names.rs:36`](../../userland/nsh_wire/src/cap_names.rs#L36 "CAP_LIST_VERSION")) |
| count | `u8`, 0 to 64 (`MAX_CAPS`, one per bit of the kernel mask) ([`cap_names.rs:30`](../../userland/nsh_wire/src/cap_names.rs#L30 "MAX_CAPS")) |
| each name | `bytes8(1..32)`, capability shape ([`cap_names.rs:56-57`](../../userland/nsh_wire/src/cap_names.rs#L56-L57 "MAX_CAP_NAME")) |

- Names are in strictly ascending byte order: no name twice, one encoding ([`cap_names.rs:58-60`](../../userland/nsh_wire/src/cap_names.rs#L58-L60 "before")). Whether a list may be empty is set by the body that carries it.
- Version 1 had no version byte and a count of 0 to 48. A version 1 list is refused (`BodyVersion`); a version 1 reader refuses a version 2 list as a count over 48 (`Oversize`) ([`cap_names.rs:34-35`](../../userland/nsh_wire/src/cap_names.rs#L34-L35 "BodyVersion"), [`cap_names.rs:47`](../../userland/nsh_wire/src/cap_names.rs#L47 "BodyVersion")). A list is never cut to fit ([`cap_names_write.rs:27`](../../userland/nsh_wire/src/cap_names_write.rs#L27 "Oversize")).
- A name the kernel lacks is refused where names map to bits ([`userland/nsh_roles/src/cap_set.rs:36`](../../userland/nsh_roles/src/cap_set.rs#L36 "Unknown")).

Implemented in: [`userland/nsh_wire/src/cap_names.rs:45`](../../userland/nsh_wire/src/cap_names.rs#L45 "read"), [`userland/nsh_wire/src/cap_names_write.rs:25`](../../userland/nsh_wire/src/cap_names_write.rs#L25 "write").
