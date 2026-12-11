# nsh/1 handshake frames

The frames that end the handshake: the proof of the host, the login of the user, its
answer and `ABORT`. Framing, keys and sealing are in [nsh-v1-wire.md](nsh-v1-wire.md).

## HOST_PROOF

The server proof of the host. Sealed with `s2c_hs`.

| Field | Size |
|---|---|
| host key | `HybridPublic`, 1984 |
| enrolment certificate | `bytes16(1..4205)`, an `nsh-enrol/1` ([nsh-v1-attest.md](nsh-v1-attest.md)) |
| attestation document | `bytes32(1..1 114 112)`, `NONOSATT` version 6 ([nonosatt-v6.md](nonosatt-v6.md)) |
| registry entries | `bytes32(45..46 080)`, a whole number of 45-byte entries, 1 to 1024 of them |
| signature | `HybridSig`, 3373 |

- The certificate is parsed as `nsh-enrol/1` when `HOST_PROOF` is parsed.
- The document is parsed by the attestation checker.
- The entries are held to their 45-byte size here, and checked in step 7
  ([nsh-v1-attest.md](nsh-v1-attest.md)). They are sent in the order the
  kernel folds them: ascending pid.
- `MAX_ENROL` = 4205: the fixed fields, a 253-byte host name and eight
  boot applications.
- `MAX_DOC` = 1 048 576 + 65 536 = 1 114 112.

The host keys sign `SHA-512("nsh/1 host-sig\0" || TH(HOST_PROOF without its signatures))`.
The signed bytes are every field before `signature`. The client verifies
both halves before any other check of the host. A failure is answered
`ABORT(POLICY)`.

Implemented in: `userland/nsh_wire/src/host_proof.rs`, `userland/nsh_client/src/client/proof.rs`, `userland/nsh_attest/src/evidence_verify.rs`, `src/security/attest_registry/order.rs`.

## USER_AUTH

The client proof of the user. Sealed with `c2s_hs`. It is sent only
after the client has accepted the host.

| Field | Size |
|---|---|
| user key | `HybridPublic`, 1984 |
| grant | `bytes16(1..12 516)`, an `nsh-grant/1` base grant ([nsh-v1-roles-formats.md](nsh-v1-roles-formats.md)) |
| signature | `HybridSig`, 3373 |

- The grant must be a base grant. An escalation grant here is refused
  (`PROTOCOL`).
- `MAX_GRANT` = 12 516: every list full and every name at its cap.
- The user key signs `SHA-512("nsh/1 user-sig\0" || TH(USER_AUTH without its signatures))`.
  The transcript at that point holds the accepted `HOST_PROOF`.
- Before it connects, the client checks that the grant parses, is a base
  grant, and names its own key as `subject`. Before it seals `USER_AUTH`,
  it reads the body back with the parser of the server.

Implemented in: `userland/nsh_wire/src/user_auth.rs`, `userland/nsh_client/src/client/user.rs`, `userland/nsh_client/src/client/grant.rs`.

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

- `idle_s` is the idle timeout of the server. When no `INPUT`, `WINDOW` or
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
| Before keys: the answer of the server to `CLIENT_HELLO` | plaintext | `VERSION` (2), `BUSY` (5), `UNATTESTED` (6), `UNENROLLED` (7) |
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
- `LIMIT` (4) from the server: the handshake ran past the deadline of the host.
- `UNATTESTED` (6) says the host has no TPM, so it has no host keys and no
  attestation, and serves no one. It is sent in plaintext only, before
  keys; nothing is faked in the place of the attestation.
- `UNENROLLED` (7) says the machine of the host does not hold the records a
  connection needs, or holds ones that do not open: its enrolment
  certificate, its role table and anchor, its revocation list, or a table
  or list older than one it already served under. Plaintext only, before
  keys. A stale revocation list is not this: the host admits the
  connection and refuses the login `REVOCATION_STALE`.

Implemented in: `userland/nsh_server/src/server/busy.rs`, `userland/nsh_server/src/why.rs`.

Implemented in: `userland/nsh_wire/src/session_codes.rs`, `userland/nsh_wire/src/reason_sets.rs`, `userland/nsh_client/src/client/end.rs`, `userland/nsh_client/src/client/hello.rs`.
