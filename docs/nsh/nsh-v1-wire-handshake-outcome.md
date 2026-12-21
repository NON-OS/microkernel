# nsh/1 handshake frames: the outcome

This page gives the bodies of the AUTH_OK, AUTH_REFUSED and ABORT frames that end the handshake.

## AUTH_OK

Sealed with `s2c_hs`. It closes the handshake.

| Field | Size | Range |
|---|---|---|
| `session_id` | 16 bytes ([`nsh_wire/src/auth_ok.rs:23`](../../userland/nsh_wire/src/auth_ok.rs#L23 "SESSION_ID_LEN")) | |
| `idle_s` | `u32` | 1 to 86 400 s ([`nsh_wire/src/auth_ok.rs:61-66`](../../userland/nsh_wire/src/auth_ok.rs#L61-L66 "idle")) |
| `caps` | capability list | 0 to 64 names ([`nsh_wire/src/cap_names.rs:30`](../../userland/nsh_wire/src/cap_names.rs#L30 "MAX_CAPS")) |

The client reads the fields in that order and refuses trailing bytes
([`nsh_wire/src/auth_ok.rs:38-45`](../../userland/nsh_wire/src/auth_ok.rs#L38-L45 "parse")).

- `caps` names the capabilities the session capsule was given. The host
  may give fewer than the grant allows, never more, and never none
  ([`nsh_server/src/server/admit.rs:35`](../../userland/nsh_server/src/server/admit.rs#L35 "within")).
- `AUTH_OK` is added to the transcript. The session keys are derived under
  `TH(AUTH_OK)` and replace the handshake keys
  ([`nsh_client/src/client/auth.rs:42-45`](../../userland/nsh_client/src/client/auth.rs#L42-L45 "push")).
- `idle_s` is the server idle timeout. When no `INPUT`, `WINDOW` or
  `SIGNAL` has arrived for that long, the server stops the shell and the
  session ends with end reason 3
  ([`nsh_server/src/server/tick_session.rs:46-52`](../../userland/nsh_server/src/server/tick_session.rs#L46-L52 "idle_ms"),
  [`nsh_server/src/end_reason.rs:28`](../../userland/nsh_server/src/end_reason.rs#L28 "Idle")).
  A `KEEPALIVE` does not hold the timeout off
  ([`nsh_server/src/server/session.rs:56-60`](../../userland/nsh_server/src/server/session.rs#L56-L60 "KEEPALIVE")).

## AUTH_REFUSED

Sealed with `s2c_hs`.

| Field | Size | Range |
|---|---|---|
| reason | `u16` | 16 to 24 ([`nsh_wire/src/reason_sets.rs:40-41`](../../userland/nsh_wire/src/reason_sets.rs#L40-L41 "refuses_login")) |

Only login reasons may be carried ([nsh-v1-wire-session.md](nsh-v1-wire-session.md),
"Reason codes"), and the client parses the body against that set
([`nsh_wire/src/session_codes.rs:40-41`](../../userland/nsh_wire/src/session_codes.rs#L40-L41 "auth_refused"),
[`nsh_client/src/client/auth.rs:33-34`](../../userland/nsh_client/src/client/auth.rs#L33-L34 "AuthRefused")).
Both sides close after it: the server drops its keys once the frame is
sent ([`nsh_server/src/server/auth_end.rs:36-37`](../../userland/nsh_server/src/server/auth_end.rs#L36-L37 "AuthRefused")).

## ABORT

| Field | Size |
|---|---|
| reason | `u16` |

| When | Protection | Reasons allowed |
|---|---|---|
| Before keys: the server answer to `CLIENT_HELLO` | plaintext | `VERSION` (2), `BUSY` (5), `UNATTESTED` (6), `UNENROLLED` (7) ([`nsh_wire/src/reason_sets.rs:29-30`](../../userland/nsh_wire/src/reason_sets.rs#L29-L30 "before_keys")) |
| After `SERVER_HELLO` | sealed | 1 to 5: `PROTOCOL`, `VERSION`, `POLICY`, `LIMIT`, `BUSY` ([`nsh_wire/src/reason_sets.rs:35-36`](../../userland/nsh_wire/src/reason_sets.rs#L35-L36 "ends_session")) |

The codes are those of [`nsh_wire/src/reason.rs:47-54`](../../userland/nsh_wire/src/reason.rs#L47-L54 "Ok").

- Before keys exist, only `VERSION`, `BUSY`, `UNATTESTED` and `UNENROLLED`
  can be told: nothing about the peer is known
  ([`nsh_server/src/server/busy.rs:34-35`](../../userland/nsh_server/src/server/busy.rs#L34-L35 "turned_away")).
- The client sends `ABORT` only once keys exist. A refusal of
  `SERVER_HELLO` itself is not answered
  ([`nsh_client/src/client/end.rs:36`](../../userland/nsh_client/src/client/end.rs#L36 "sealer"),
  [`nsh_client/src/client/hello.rs:43`](../../userland/nsh_client/src/client/hello.rs#L43 "sealer")).
- A refused host is told `ABORT(POLICY)` and nothing more
  ([`nsh_client/src/client/end.rs:31`](../../userland/nsh_client/src/client/end.rs#L31 "Policy")).
- `ABORT` never carries `OK` (0): neither reason set holds it
  ([`nsh_wire/src/session_codes.rs:31-38`](../../userland/nsh_wire/src/session_codes.rs#L31-L38 "plain_abort")).
- After `ABORT`, the sender closes and drops its keys
  ([`nsh_server/src/server/end.rs:32-44`](../../userland/nsh_server/src/server/end.rs#L32-L44 "abort"),
  [`nsh_client/src/client/end.rs:38-40`](../../userland/nsh_client/src/client/end.rs#L38-L40 "Abort")).

- `BUSY` (5) says the host cannot serve the connection now. It is sent
  in plaintext, before keys, to a newcomer while a session runs
  ([`capsule_nsh_front/src/newcomers.rs:40`](../../userland/capsule_nsh_front/src/newcomers.rs#L40 "busy")),
  and when nsh.attest gave no host keys or records
  ([`capsule_nsh_front/src/unready.rs:53`](../../userland/capsule_nsh_front/src/unready.rs#L53 "NoAnswer")).
  Sealed, it is sent when the kernel cannot attest and when the host
  could not start an admitted session or escalation
  ([`nsh_server/src/why.rs:59`](../../userland/nsh_server/src/why.rs#L59 "Busy")).
- `LIMIT` (4) from the server: the handshake ran past the host deadline
  ([`nsh_server/src/why.rs:58`](../../userland/nsh_server/src/why.rs#L58 "HandshakeTime")).
- `UNATTESTED` (6) says the host has no TPM, so it has no host keys and no
  attestation, and serves no one. It is sent in plaintext only, before
  keys ([`capsule_nsh_front/src/unready.rs:52`](../../userland/capsule_nsh_front/src/unready.rs#L52 "NoTpm")).
- `UNENROLLED` (7) says the host machine does not hold the records a
  connection needs, or holds ones that do not open: its enrolment
  certificate, its role table and anchor, its revocation list, or a table
  or list older than one it already served under
  ([`capsule_nsh_front/src/unready.rs:38-45`](../../userland/capsule_nsh_front/src/unready.rs#L38-L45 "Missing"),
  [`capsule_nsh_front/src/unready.rs:54-55`](../../userland/capsule_nsh_front/src/unready.rs#L54-L55 "Missing")).
  Plaintext only, before keys. A stale revocation list is not this: the
  host admits the connection and refuses the login `REVOCATION_STALE`
  ([`nsh_server/src/server/auth_end.rs:30`](../../userland/nsh_server/src/server/auth_end.rs#L30 "RevocationStale")).
