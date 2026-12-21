# nsh/1 wire format: frames

This page gives the layout of a frame, the frame types, and the caps allowed at each stage.

## Frames

A frame is laid out as [`userland/nsh_wire/src/frame.rs:17-22`](../../userland/nsh_wire/src/frame.rs#L17-L22 "len") gives it.

| Field | Size | Notes |
|---|---|---|
| `len` | `u32` LE | Number of bytes after this field ([`frame.rs:37`](../../userland/nsh_wire/src/frame.rs#L37 "from_le_bytes")). |
| `type` | 1 | Frame type. Sealed after the hellos. |
| `body` | `len - 1` (plaintext) or `len - 17` (sealed) | Sealed after the hellos ([`expect.rs:43-46`](../../userland/nsh_wire/src/expect.rs#L43-L46 "sealed")). |
| `tag` | 16 | Poly1305 tag. Sealed frames only ([`limits.rs:22`](../../userland/nsh_wire/src/limits.rs#L22 "TAG_LEN")). |

- The two hellos are plaintext: `len = 1 + body length` ([`frame.rs:83`](../../userland/nsh_wire/src/frame.rs#L83 "checked_add")).
- Every frame after the hellos is sealed: `len = 1 + body length + 16`
  until `AUTH_OK` ([`frame.rs:69-75`](../../userland/nsh_wire/src/frame.rs#L69-L75 "len_field")). Once the session runs the plaintext is padded to a
  fixed bucket and `len` is that bucket plus 16; a session frame whose
  `len` less 16 is not a bucket is refused as short
  ([nsh-v1-wire-pace.md](nsh-v1-wire-pace.md), [`frame.rs:44-45`](../../userland/nsh_wire/src/frame.rs#L44-L45 "BUCKETS"), [`pad.rs:30`](../../userland/nsh_wire/src/pad.rs#L30 "BUCKETS")).
- The receiver judges `len` against the cap of its stage as soon as the four
  bytes arrive, before it keeps any body byte ([`userland/nsh_client/src/framer.rs:50-51`](../../userland/nsh_client/src/framer.rs#L50-L51 "wire_len")). It refuses `len > cap + t`
  (oversize) and `len < 1 + t` (short), where `t` is 16 for a sealed stage
  and 0 otherwise ([`frame.rs:36-43`](../../userland/nsh_wire/src/frame.rs#L36-L43 "wire_len")).
- After opening, the type byte and body together may not exceed the cap ([`frame.rs:54`](../../userland/nsh_wire/src/frame.rs#L54 "Oversize")).
- A type byte that names no frame type is refused ([`kind.rs:64`](../../userland/nsh_wire/src/kind.rs#L64 "UnknownType")). A known type that the
  receiving stage does not admit is refused as out of order ([`frame.rs:62`](../../userland/nsh_wire/src/frame.rs#L62 "Order")). Both are
  answered `PROTOCOL` ([`error.rs:56`](../../userland/nsh_wire/src/error.rs#L56 "Protocol")).
- A sender computes `len` from the cap of the stage the receiver is in,
  and does not send a frame the receiver would refuse for size ([`frame.rs:69-73`](../../userland/nsh_wire/src/frame.rs#L69-L73 "len_field")).

Implemented in: [`userland/nsh_wire/src/frame.rs:36`](../../userland/nsh_wire/src/frame.rs#L36 "wire_len"), [`userland/nsh_client/src/framer.rs:39`](../../userland/nsh_client/src/framer.rs#L39 "fill").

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

The codes are [`kind.rs:24-42`](../../userland/nsh_wire/src/kind.rs#L24-L42 "Kind"); who may send each follows from what each receiving stage admits
([`expect.rs:63-78`](../../userland/nsh_wire/src/expect.rs#L63-L78 "admits")).

Implemented in: [`userland/nsh_wire/src/kind.rs:45`](../../userland/nsh_wire/src/kind.rs#L45 "from_byte").

### Caps per stage

The cap counts the type byte and the body, not the length field or the tag ([`frame.rs:38`](../../userland/nsh_wire/src/frame.rs#L38 "cap")).
Stages and caps are [`expect.rs:25-61`](../../userland/nsh_wire/src/expect.rs#L25-L61 "Expect"); the values are [`limits.rs:26-41`](../../userland/nsh_wire/src/limits.rs#L26-L41 "HELLO_CAP").

| Receiving stage | Who is in it | Admits | Cap | Sealed |
|---|---|---|---|---|
| `ClientHello` | server, before anything | `CLIENT_HELLO` | `HELLO_CAP` = 2048 | no |
| `ServerHello` | client, after its hello | `SERVER_HELLO`, `ABORT` | `HELLO_CAP` = 2048 | no |
| `HostProof` | client, after `SERVER_HELLO` | `HOST_PROOF`, `ABORT` | `AUTH_CAP` = 1 179 648 (1152 KiB) | yes |
| `UserAuth` | server, after `HOST_PROOF` | `USER_AUTH`, `ABORT` | `USER_AUTH_CAP` = 11 066 | yes |
| `AuthResult` | client, after `USER_AUTH` | `AUTH_OK`, `AUTH_REFUSED`, `ABORT` | `AUTH_RESULT_CAP` = 2 135 | yes |
| `ServerSession` | server, after `AUTH_OK` | `INPUT`, `WINDOW`, `SIGNAL`, `KEEPALIVE`, `ESCALATE`, `CLOSE`, `ABORT` | `SESSION_CAP` = 16 387 | yes |
| `ClientSession` | client, after `AUTH_OK` | `OUTPUT`, `KEEPALIVE`, `ESCALATE_RESULT`, `EXIT`, `RECORD`, `CLOSE`, `ABORT` | `SESSION_CAP` = 16 387 | yes |

`SESSION_CAP` is 3 + `MAX_DATA`, where `MAX_DATA` = 16 384: the type byte, the `u16` body length and the body of a padded session frame ([`limits.rs:24`](../../userland/nsh_wire/src/limits.rs#L24 "MAX_DATA"), [`limits.rs:41`](../../userland/nsh_wire/src/limits.rs#L41 "SESSION_CAP"), [`pad.rs:27`](../../userland/nsh_wire/src/pad.rs#L27 "HEAD")).

`USER_AUTH_CAP` is 1 + the largest legal `USER_AUTH` body: the
hybrid key of the user (1984), the `u16` length of the grant (2), the largest base grant
(`MAX_BASE_GRANT` = 5706, which is `MAX_GRANT` less the two approvals only an
escalation carries) and the signature (3373) ([`user_auth.rs:46-50`](../../userland/nsh_wire/src/user_auth.rs#L46-L50 "MAX_BASE_GRANT")). A `USER_AUTH` holding an escalation grant is refused by its parser ([`user_auth.rs:66-67`](../../userland/nsh_wire/src/user_auth.rs#L66-L67 "Base")).
`AUTH_RESULT_CAP` is 1 + the largest `AUTH_OK` body: the session id (16), the
idle timeout (4) and a full capability list (2 + 64 × 33) ([`auth_ok.rs:26`](../../userland/nsh_wire/src/auth_ok.rs#L26 "MAX_AUTH_OK")): version 2 grew
`MAX_AUTH_OK` by 16 × (1 + 32) = 528 bytes plus the version byte, 529 in all, as it grew `MAX_GRANT` ([`cap_names.rs:32-35`](../../userland/nsh_wire/src/cap_names.rs#L32-L35 "version")).
`AUTH_REFUSED` and `ABORT` are three bytes framed. Only `HOST_PROOF`, which carries the attestation document, needs `AUTH_CAP` ([`limits.rs:32`](../../userland/nsh_wire/src/limits.rs#L32 "AUTH_CAP")).

Implemented in: [`userland/nsh_wire/src/expect.rs:53`](../../userland/nsh_wire/src/expect.rs#L53 "cap"), [`userland/nsh_wire/src/limits.rs:20`](../../userland/nsh_wire/src/limits.rs#L20 "LEN_BYTES").
