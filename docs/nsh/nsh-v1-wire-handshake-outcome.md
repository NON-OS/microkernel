# nsh/1 handshake frames: the outcome

This page gives the bodies of the AUTH_OK, AUTH_REFUSED and ABORT frames that end the handshake.

## AUTH_OK

Sealed with `s2c_hs`. It closes the handshake.

| Field | Size | Range |
|---|---|---|
| `session_id` | 16 | |
| `idle_s` | `u32` | 1 to 86 400 |
| `caps` | capability list | 0 to 64 names |

- `caps` names the capabilities the session capsule was given.
- `AUTH_OK` is added to the transcript. The session keys are derived under
  `TH(AUTH_OK)`.

- `idle_s` is the server idle timeout. When no `INPUT`, `WINDOW` or
  `SIGNAL` has arrived for that long, the server stops the shell and the
  session ends with end reason 3.

Implemented in: `userland/nsh_server/src/server/admit.rs`, `userland/nsh_server/src/server/tick.rs`.

Implemented in: `userland/nsh_wire/src/auth_ok.rs`, `userland/nsh_client/src/client/auth.rs`.

## AUTH_REFUSED

Sealed with `s2c_hs`.

| Field | Size | Range |
|---|---|---|
| reason | `u16` | 16 to 24 |

Only login reasons may be carried ([nsh-v1-wire-session.md](nsh-v1-wire-session.md),
"Reason codes"). Both sides close after it.

Implemented in: `userland/nsh_wire/src/session_codes.rs`, `userland/nsh_wire/src/reason_sets.rs`, `userland/nsh_client/src/client/auth.rs`.

## ABORT

| Field | Size |
|---|---|
| reason | `u16` |

| When | Protection | Reasons allowed |
|---|---|---|
| Before keys: the server answer to `CLIENT_HELLO` | plaintext | `VERSION` (2), `BUSY` (5), `UNATTESTED` (6), `UNENROLLED` (7) |
| After `SERVER_HELLO` | sealed | 1 to 5: `PROTOCOL`, `VERSION`, `POLICY`, `LIMIT`, `BUSY` |

- Before keys exist, only `VERSION`, `BUSY`, `UNATTESTED` and `UNENROLLED`
  can be told: nothing about the peer is known.
- The client sends `ABORT` only once keys exist. A refusal of
  `SERVER_HELLO` itself is not answered.
- A refused host is told `ABORT(POLICY)` and nothing more.
- `ABORT` never carries `OK` (0).
- After `ABORT`, the sender closes.

- `BUSY` (5) says the host cannot serve the connection now. It is sent
  in plaintext, before keys, by a host at its connection limit. Sealed,
  it is sent when the kernel cannot attest, when the host could not start
  an admitted session or escalation, and never for anything the client
  did.
- `LIMIT` (4) from the server: the handshake ran past the host deadline.
- `UNATTESTED` (6) says the host has no TPM, so it has no host keys and no
  attestation, and serves no one. It is sent in plaintext only, before
  keys; nothing is faked in the place of the attestation.
- `UNENROLLED` (7) says the host machine does not hold the records a
  connection needs, or holds ones that do not open: its enrolment
  certificate, its role table and anchor, its revocation list, or a table
  or list older than one it already served under. Plaintext only, before
  keys. A stale revocation list is not this: the host admits the
  connection and refuses the login `REVOCATION_STALE`.

Implemented in: `userland/nsh_server/src/server/busy.rs`, `userland/nsh_server/src/why.rs`.

Implemented in: `userland/nsh_wire/src/session_codes.rs`, `userland/nsh_wire/src/reason_sets.rs`, `userland/nsh_client/src/client/end.rs`, `userland/nsh_client/src/client/hello.rs`.
