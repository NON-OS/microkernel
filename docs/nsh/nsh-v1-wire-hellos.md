# nsh/1 wire format: hellos, transcript and constants

This page gives the two hello messages, how the transcript is built, and the constants of the protocol.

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
