# nsh/1 handshake frames: HOST_PROOF and USER_AUTH

This page gives the bodies of the HOST_PROOF and USER_AUTH frames.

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
  it reads the body back with the server parser.

Implemented in: `userland/nsh_wire/src/user_auth.rs`, `userland/nsh_client/src/client/user.rs`, `userland/nsh_client/src/client/grant.rs`.
