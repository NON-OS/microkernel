# nsh/1 wire format: frames

This page gives the layout of a frame, the frame types, and the caps allowed at each stage.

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
