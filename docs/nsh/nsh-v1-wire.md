# nsh/1 wire format

This part covers framing, the handshake frames and the cryptography under
them. Session frames are in [nsh-v1-wire-session.md](nsh-v1-wire-session.md).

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

## Frames

| Field | Size | Notes |
|---|---|---|
| `len` | `u32` LE | Number of bytes after this field. |
| `type` | 1 | Frame type. Sealed after the hellos. |
| `body` | `len - 1` (plaintext) or `len - 17` (sealed) | Sealed after the hellos. |
| `tag` | 16 | Poly1305 tag. Sealed frames only. |

- The two hellos are plaintext: `len = 1 + body length`.
- Every frame after the hellos is sealed: `len = 1 + body length + 16`
  until `AUTH_OK`. Once the session runs the plaintext is padded to a
  fixed bucket and `len` is that bucket plus 16; a session frame whose
  `len` less 16 is not a bucket is refused as short
  ([nsh-v1-wire-pace.md](nsh-v1-wire-pace.md)).
- The receiver judges `len` against the cap of its stage as soon as the four
  bytes arrive, before it keeps any body byte. It refuses `len > cap + t`
  (oversize) and `len < 1 + t` (short), where `t` is 16 for a sealed stage
  and 0 otherwise.
- After opening, the type byte and body together may not exceed the cap.
- A type byte that names no frame type is refused. A known type that the
  receiving stage does not admit is refused as out of order. Both are
  answered `PROTOCOL`.
- A sender computes `len` from the cap of the stage the receiver is in,
  and does not send a frame the receiver would refuse for size.

Implemented in: `userland/nsh_wire/src/frame.rs`, `userland/nsh_client/src/framer.rs`.

### Frame types

| Type | Name | Sent by |
|---|---|---|
| `0x01` | `CLIENT_HELLO` | client |
| `0x02` | `SERVER_HELLO` | server |
| `0x10` | `HOST_PROOF` | server |
| `0x20` | `USER_AUTH` | client |
| `0x21` | `AUTH_OK` | server |
| `0x22` | `AUTH_REFUSED` | server |
| `0x30` | `INPUT` | client |
| `0x31` | `OUTPUT` | server |
| `0x32` | `WINDOW` | client |
| `0x33` | `SIGNAL` | client |
| `0x34` | `KEEPALIVE` | both |
| `0x40` | `ESCALATE` | client |
| `0x41` | `ESCALATE_RESULT` | server |
| `0x50` | `EXIT` | server |
| `0x51` | `RECORD` | server |
| `0x52` | `CLOSE` | both |
| `0x7F` | `ABORT` | both |

Implemented in: `userland/nsh_wire/src/kind.rs`.

### Caps per stage

The cap counts the type byte and the body, not the length field or the tag.

| Receiving stage | Who is in it | Admits | Cap | Sealed |
|---|---|---|---|---|
| `ClientHello` | server, before anything | `CLIENT_HELLO` | `HELLO_CAP` = 2048 | no |
| `ServerHello` | client, after its hello | `SERVER_HELLO`, `ABORT` | `HELLO_CAP` = 2048 | no |
| `HostProof` | client, after `SERVER_HELLO` | `HOST_PROOF`, `ABORT` | `AUTH_CAP` = 1 179 648 (1152 KiB) | yes |
| `UserAuth` | server, after `HOST_PROOF` | `USER_AUTH`, `ABORT` | `USER_AUTH_CAP` = 11 066 | yes |
| `AuthResult` | client, after `USER_AUTH` | `AUTH_OK`, `AUTH_REFUSED`, `ABORT` | `AUTH_RESULT_CAP` = 2 135 | yes |
| `ServerSession` | server, after `AUTH_OK` | `INPUT`, `WINDOW`, `SIGNAL`, `KEEPALIVE`, `ESCALATE`, `CLOSE`, `ABORT` | `SESSION_CAP` = 16 387 | yes |
| `ClientSession` | client, after `AUTH_OK` | `OUTPUT`, `KEEPALIVE`, `ESCALATE_RESULT`, `EXIT`, `RECORD`, `CLOSE`, `ABORT` | `SESSION_CAP` = 16 387 | yes |

`SESSION_CAP` is 3 + `MAX_DATA`, where `MAX_DATA` = 16 384: the type byte, the `u16` body length and the body of a padded session frame.

`USER_AUTH_CAP` is 1 + the largest legal `USER_AUTH` body: the
hybrid key of the user (1984), the `u16` length of the grant (2), the largest base grant
(`MAX_BASE_GRANT` = 5706, which is `MAX_GRANT` less the two approvals only an
escalation carries) and the signature (3373). An escalation grant always carries an approval, so a `USER_AUTH` holding one is refused at its length.
`AUTH_RESULT_CAP` is 1 + the largest `AUTH_OK` body: the session id (16), the
idle timeout (4) and a full capability list (2 + 64 × 33): version 2 grew
`MAX_AUTH_OK` by 16 × (1 + 32) = 528 bytes plus the version byte, 529 in all, as it grew `MAX_GRANT`.
`AUTH_REFUSED` and `ABORT` are three bytes framed. Only `HOST_PROOF`, which carries the attestation document, needs `AUTH_CAP`.

Implemented in: `userland/nsh_wire/src/expect.rs`, `userland/nsh_wire/src/limits.rs`.

## The hellos

Both hellos share a 10-byte preamble.

| Offset | Field | Size | Value |
|---|---|---|---|
| 0 | magic | 4 | `NSH1` |
| 4 | version | `u16` | 2 |
| 6 | suite | `u16` | 1 |
| 8 | flags | `u16` | 0 |

`CLIENT_HELLO` body, 1258 bytes:

| Offset | Field | Size |
|---|---|---|
| 0 | preamble | 10 |
| 10 | `client_random` | 32 |
| 42 | X-Wing encapsulation key | 1216 |

`SERVER_HELLO` body, 1162 bytes:

| Offset | Field | Size |
|---|---|---|
| 0 | preamble | 10 |
| 10 | `server_random` | 32 |
| 42 | X-Wing ciphertext | 1120 |

- The preamble is judged first. A wrong magic is `PROTOCOL`. A version
  other than 3 or a suite other than 1 is `VERSION`, whatever the size of
  the hello. Non-zero flags are `PROTOCOL`.
- After the preamble, the body must be exactly the random and the key or
  ciphertext: nothing short, nothing more.
- The client makes its X-Wing key pair from 32 fresh random bytes made for
  this one connection. The key pair is used once: decapsulation consumes it.
- The server encapsulates to the client key with 64 fresh random bytes
  used for nothing else. An encapsulation key that is not a valid X-Wing
  key is refused.
- Both sides then hold the same 32-byte shared secret `ss`.

Implemented in: `userland/nsh_wire/src/hello.rs`, `userland/nsh_wire/src/hello_preamble.rs`, `userland/nsh_crypto/src/kem.rs`, `userland/nsh_client/src/client/new.rs`, `userland/nsh_client/src/client/hello.rs`.

## The transcript

The transcript is a SHA-512 chain over every handshake frame, in the
order the frames crossed the wire.

```
TH0      = SHA-512("nsh/1 transcript\0")
TH(F)    = SHA-512(TH(previous) || n || type || body)
n        = u32 LE, 1 + body length
```

- `n` is the plaintext length of type and body, whether or not the frame
  was sealed. The tag is not included.
- `TH(F)` is the chain value after frame `F` is added.
- The frames added are `CLIENT_HELLO`, `SERVER_HELLO`, `HOST_PROOF`,
  `USER_AUTH` and `AUTH_OK`, in that order. Session frames are not added.
- `TH(F without its signatures)` is one link over the bytes of `F` body
  before its trailing `HybridSig`, with `n = 1 + that length`, made from
  the chain as it stood before `F`. It does not change the chain.
- `HOST_PROOF` is added only after the client has accepted the host.

Implemented in: `userland/nsh_crypto/src/transcript.rs`, `userland/nsh_client/src/client/proof.rs`, `userland/nsh_client/src/client/user.rs`, `userland/nsh_client/src/client/auth.rs`.

Keys, labels and sealed frames are in [nsh-v1-wire-keys.md](nsh-v1-wire-keys.md).

`HOST_PROOF`, `USER_AUTH`, `AUTH_OK`, `AUTH_REFUSED` and `ABORT` are in
[nsh-v1-wire-handshake.md](nsh-v1-wire-handshake.md).

## Constants

| Name | Value |
|---|---|
| `LEN_BYTES` | 4 |
| `TAG_LEN` | 16 |
| `MAX_DATA` | 16 384 |
| `HELLO_CAP` | 2048 |
| `AUTH_CAP` | 1 179 648 |
| `SESSION_CAP` | 16 387 |
| `CLIENT_HELLO_LEN` | 1258 |
| `SERVER_HELLO_LEN` | 1162 |
| `MAX_ENROL` | 4205 |
| `MAX_DOC` | 1 114 112 |
| `ENTRY_LEN` | 45 |
| `MAX_ENTRIES` | 1024 |
| `MAX_GRANT` | 12 516 |
| `SESSION_ID_LEN` | 16 |
| `MAX_IDLE_S` | 86 400 |
| `MAX_CAPS` | 64 |
| `CAP_LIST_VERSION` | `0x82` |
| `MAX_CAP_NAME` | 32 |
| `MAX_SEALED_FRAMES` | 2^32 |
| `MAX_SEALED_BYTES` | 2^32 |

Implemented in: `userland/nsh_wire/src/limits.rs`, `userland/nsh_wire/src/lib.rs`, `userland/nsh_crypto/src/count.rs`.
