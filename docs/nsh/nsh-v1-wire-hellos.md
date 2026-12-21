# nsh/1 wire format: hellos, transcript and constants

This page gives the two hello messages, how the transcript is built, and the constants of the protocol.

## The hellos

Both hellos share a 10-byte preamble ([`userland/nsh_wire/src/hello_preamble.rs:22-31`](../../userland/nsh_wire/src/hello_preamble.rs#L22-L31 "open"), [`hello.rs:36`](../../userland/nsh_wire/src/hello.rs#L36 "PREAMBLE")).

| Offset | Field | Size | Value |
|---|---|---|---|
| 0 | magic | 4 | `NSH1` ([`hello.rs:26`](../../userland/nsh_wire/src/hello.rs#L26 "MAGIC")) |
| 4 | version | `u16` | 3 ([`hello.rs:31`](../../userland/nsh_wire/src/hello.rs#L31 "VERSION")) |
| 6 | suite | `u16` | 1 ([`hello.rs:32`](../../userland/nsh_wire/src/hello.rs#L32 "SUITE")) |
| 8 | flags | `u16` | 0 ([`hello_preamble.rs:30`](../../userland/nsh_wire/src/hello_preamble.rs#L30 "zero")) |

`CLIENT_HELLO` body, 1258 bytes ([`hello.rs:37`](../../userland/nsh_wire/src/hello.rs#L37 "CLIENT_HELLO_LEN")):

| Offset | Field | Size |
|---|---|---|
| 0 | preamble | 10 |
| 10 | `client_random` | 32 ([`hello.rs:33`](../../userland/nsh_wire/src/hello.rs#L33 "RANDOM_LEN")) |
| 42 | X-Wing encapsulation key | 1216 ([`hello.rs:34`](../../userland/nsh_wire/src/hello.rs#L34 "XWING_EK_LEN")) |

`SERVER_HELLO` body, 1162 bytes ([`hello.rs:38`](../../userland/nsh_wire/src/hello.rs#L38 "SERVER_HELLO_LEN")):

| Offset | Field | Size |
|---|---|---|
| 0 | preamble | 10 |
| 10 | `server_random` | 32 |
| 42 | X-Wing ciphertext | 1120 ([`hello.rs:35`](../../userland/nsh_wire/src/hello.rs#L35 "XWING_CT_LEN")) |

- The preamble is judged first. A wrong magic is `PROTOCOL`. A version
  other than 3 or a suite other than 1 is `VERSION`, whatever the size of
  the hello. Non-zero flags are `PROTOCOL` ([`hello_preamble.rs:25-30`](../../userland/nsh_wire/src/hello_preamble.rs#L25-L30 "Magic"), [`error.rs:52-57`](../../userland/nsh_wire/src/error.rs#L52-L57 "reason")).
- After the preamble, the body must be exactly the random and the key or
  ciphertext: nothing short, nothing more ([`hello.rs:56-57`](../../userland/nsh_wire/src/hello.rs#L56-L57 "finish")).
- The client makes its X-Wing key pair from 32 fresh random bytes made for
  this one connection. The key pair is used once: decapsulation consumes it
  ([`userland/nsh_crypto/src/kem.rs:34-48`](../../userland/nsh_crypto/src/kem.rs#L34-L48 "seed")).
- The server encapsulates to the client key with 64 fresh random bytes
  used for nothing else ([`userland/nsh_server/src/server/hello.rs:44-49`](../../userland/nsh_server/src/server/hello.rs#L44-L49 "seed")). An encapsulation key that is not a valid X-Wing
  key is refused ([`kem.rs:58`](../../userland/nsh_crypto/src/kem.rs#L58 "BadKey")).
- Both sides then hold the same 32-byte shared secret `ss` ([`kem.rs:20-21`](../../userland/nsh_crypto/src/kem.rs#L20-L21 "secret")).

Implemented in: [`userland/nsh_wire/src/hello.rs:53`](../../userland/nsh_wire/src/hello.rs#L53 "parse"), [`userland/nsh_wire/src/hello_preamble.rs:22`](../../userland/nsh_wire/src/hello_preamble.rs#L22 "open"), [`userland/nsh_crypto/src/kem.rs:54`](../../userland/nsh_crypto/src/kem.rs#L54 "encapsulate"), [`userland/nsh_client/src/client/new.rs:45`](../../userland/nsh_client/src/client/new.rs#L45 "ClientKem"), [`userland/nsh_client/src/client/hello.rs:38`](../../userland/nsh_client/src/client/hello.rs#L38 "ServerHello").

## The transcript

The transcript is a SHA-512 chain over every handshake frame, in the
order the frames crossed the wire ([`userland/nsh_crypto/src/transcript.rs:38-53`](../../userland/nsh_crypto/src/transcript.rs#L38-L53 "link")).

```
TH0      = SHA-512("nsh/1 transcript\0")
TH(F)    = SHA-512(TH(previous) || n || type || body)
n        = u32 LE, 1 + body length
```

- `n` is the plaintext length of type and body, whether or not the frame
  was sealed. The tag is not included ([`transcript.rs:43-45`](../../userland/nsh_crypto/src/transcript.rs#L43-L45 "to_le_bytes")).
- `TH(F)` is the chain value after frame `F` is added ([`transcript.rs:62-64`](../../userland/nsh_crypto/src/transcript.rs#L62-L64 "digest")).
- The frames added are `CLIENT_HELLO`, `SERVER_HELLO`, `HOST_PROOF`,
  `USER_AUTH` and `AUTH_OK`, in that order ([`new.rs:53`](../../userland/nsh_client/src/client/new.rs#L53 "ClientHello"), [`hello.rs:38`](../../userland/nsh_client/src/client/hello.rs#L38 "ServerHello"), [`proof.rs:57`](../../userland/nsh_client/src/client/proof.rs#L57 "HostProof"), [`user.rs:44`](../../userland/nsh_client/src/client/user.rs#L44 "UserAuth"), [`auth.rs:42`](../../userland/nsh_client/src/client/auth.rs#L42 "AuthOk")). Session frames are not added.
- `TH(F without its signatures)` is one link over the bytes of `F` body
  before its trailing `HybridSig`, with `n = 1 + that length`, made from
  the chain as it stood before `F`. It does not change the chain ([`transcript.rs:57-59`](../../userland/nsh_crypto/src/transcript.rs#L57-L59 "without_sigs")).
- `HOST_PROOF` is added only after the client has accepted the host ([`proof.rs:43-57`](../../userland/nsh_client/src/client/proof.rs#L43-L57 "without_sigs")).

Implemented in: [`userland/nsh_crypto/src/transcript.rs:28`](../../userland/nsh_crypto/src/transcript.rs#L28 "Transcript"), [`userland/nsh_client/src/client/proof.rs:57`](../../userland/nsh_client/src/client/proof.rs#L57 "push"), [`userland/nsh_client/src/client/user.rs:44`](../../userland/nsh_client/src/client/user.rs#L44 "push"), [`userland/nsh_client/src/client/auth.rs:42`](../../userland/nsh_client/src/client/auth.rs#L42 "push").

Keys, labels and sealed frames are in [nsh-v1-wire-keys.md](nsh-v1-wire-keys.md).

`HOST_PROOF`, `USER_AUTH`, `AUTH_OK`, `AUTH_REFUSED` and `ABORT` are in
[nsh-v1-wire-handshake.md](nsh-v1-wire-handshake.md).

## Constants

| Name | Value |
|---|---|
| `LEN_BYTES` | 4 ([`limits.rs:20`](../../userland/nsh_wire/src/limits.rs#L20 "LEN_BYTES")) |
| `TAG_LEN` | 16 ([`limits.rs:22`](../../userland/nsh_wire/src/limits.rs#L22 "TAG_LEN")) |
| `MAX_DATA` | 16 384 ([`limits.rs:24`](../../userland/nsh_wire/src/limits.rs#L24 "MAX_DATA")) |
| `HELLO_CAP` | 2048 ([`limits.rs:26`](../../userland/nsh_wire/src/limits.rs#L26 "HELLO_CAP")) |
| `AUTH_CAP` | 1 179 648 ([`limits.rs:32`](../../userland/nsh_wire/src/limits.rs#L32 "AUTH_CAP")) |
| `SESSION_CAP` | 16 387 ([`limits.rs:41`](../../userland/nsh_wire/src/limits.rs#L41 "SESSION_CAP")) |
| `CLIENT_HELLO_LEN` | 1258 ([`hello.rs:37`](../../userland/nsh_wire/src/hello.rs#L37 "CLIENT_HELLO_LEN")) |
| `SERVER_HELLO_LEN` | 1162 ([`hello.rs:38`](../../userland/nsh_wire/src/hello.rs#L38 "SERVER_HELLO_LEN")) |
| `MAX_ENROL` | 4205 ([`host_proof.rs:27-28`](../../userland/nsh_wire/src/host_proof.rs#L27-L28 "MAX_ENROL")) |
| `MAX_DOC` | 1 114 112 ([`host_proof.rs:30`](../../userland/nsh_wire/src/host_proof.rs#L30 "MAX_DOC")) |
| `ENTRY_LEN` | 45 ([`host_proof.rs:32`](../../userland/nsh_wire/src/host_proof.rs#L32 "ENTRY_LEN")) |
| `MAX_ENTRIES` | 1024 ([`host_proof.rs:33`](../../userland/nsh_wire/src/host_proof.rs#L33 "MAX_ENTRIES")) |
| `MAX_GRANT` | 12 516 ([`user_auth.rs:29-42`](../../userland/nsh_wire/src/user_auth.rs#L29-L42 "MAX_GRANT")) |
| `SESSION_ID_LEN` | 16 ([`auth_ok.rs:23`](../../userland/nsh_wire/src/auth_ok.rs#L23 "SESSION_ID_LEN")) |
| `MAX_IDLE_S` | 86 400 ([`auth_ok.rs:28`](../../userland/nsh_wire/src/auth_ok.rs#L28 "MAX_IDLE_S")) |
| `MAX_CAPS` | 64 ([`cap_names.rs:30`](../../userland/nsh_wire/src/cap_names.rs#L30 "MAX_CAPS")) |
| `CAP_LIST_VERSION` | `0x82` ([`cap_names.rs:36`](../../userland/nsh_wire/src/cap_names.rs#L36 "CAP_LIST_VERSION")) |
| `MAX_CAP_NAME` | 32 ([`cap_names.rs:31`](../../userland/nsh_wire/src/cap_names.rs#L31 "MAX_CAP_NAME")) |
| `MAX_SEALED_FRAMES` | 2^32 ([`count.rs:23`](../../userland/nsh_crypto/src/count.rs#L23 "MAX_SEALED_FRAMES")) |
| `MAX_SEALED_BYTES` | 2^32 ([`count.rs:24`](../../userland/nsh_crypto/src/count.rs#L24 "MAX_SEALED_BYTES")) |

Implemented in: [`userland/nsh_wire/src/limits.rs:20`](../../userland/nsh_wire/src/limits.rs#L20 "LEN_BYTES"), [`userland/nsh_wire/src/lib.rs`](../../userland/nsh_wire/src/lib.rs), [`userland/nsh_crypto/src/count.rs:23`](../../userland/nsh_crypto/src/count.rs#L23 "MAX_SEALED_FRAMES").
