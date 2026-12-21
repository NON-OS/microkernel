# nsh/1 handshake frames: HOST_PROOF and USER_AUTH

This page gives the bodies of the HOST_PROOF and USER_AUTH frames.

## HOST_PROOF

The server proof of the host. Sealed with `s2c_hs` ([`userland/nsh_client/src/client/hello.rs:44`](../../userland/nsh_client/src/client/hello.rs#L44 "Opener")).
The fields in order are those [`userland/nsh_wire/src/host_proof.rs:47-58`](../../userland/nsh_wire/src/host_proof.rs#L47-L58 "parse") reads.

| Field | Size |
|---|---|
| host key | `HybridPublic`, 1984 ([`host_proof.rs:49`](../../userland/nsh_wire/src/host_proof.rs#L49 "HybridPublic")) |
| enrolment certificate | `bytes16(1..4205)`, an `nsh-enrol/1` ([nsh-v1-attest.md](nsh-v1-attest.md), [`host_proof.rs:50`](../../userland/nsh_wire/src/host_proof.rs#L50 "MAX_ENROL")) |
| attestation document | `bytes32(1..1 114 112)`, `NONOSATT` version 6 ([nonosatt-v6.md](nonosatt-v6.md), [`host_proof.rs:51`](../../userland/nsh_wire/src/host_proof.rs#L51 "MAX_DOC"), [`nsh_attest/src/consts.rs:25`](../../userland/nsh_attest/src/consts.rs#L25 "DOC_VERSION")) |
| registry entries | `bytes32(45..46 080)`, a whole number of 45-byte entries, 1 to 1024 of them ([`host_proof.rs:52-54`](../../userland/nsh_wire/src/host_proof.rs#L52-L54 "ENTRY_LEN")) |
| signature | `HybridSig`, 3373 ([`host_proof.rs:56`](../../userland/nsh_wire/src/host_proof.rs#L56 "HybridSig")) |

- The certificate is parsed as `nsh-enrol/1` when `HOST_PROOF` is parsed ([`host_proof.rs:50`](../../userland/nsh_wire/src/host_proof.rs#L50 "Enrol")).
- The document is parsed by the attestation checker ([`host_proof.rs:19-20`](../../userland/nsh_wire/src/host_proof.rs#L19-L20 "checker")).
- The entries are held to their 45-byte size here, and checked in step 7
  ([nsh-v1-attest.md](nsh-v1-attest.md), [`nsh_attest/src/steps/registry.rs:62`](../../userland/nsh_attest/src/steps/registry.rs#L62 "registry")). They are sent in the order the
  kernel folds them: ascending pid ([`src/security/attest_registry/order.rs:33-39`](../../src/security/attest_registry/order.rs#L33-L39 "pid")).
- `MAX_ENROL` = 4205: the fixed fields, a 253-byte host name and eight
  boot applications ([`host_proof.rs:27-28`](../../userland/nsh_wire/src/host_proof.rs#L27-L28 "MAX_ENROL")).
- `MAX_DOC` = 1 048 576 + 65 536 = 1 114 112 ([`host_proof.rs:30`](../../userland/nsh_wire/src/host_proof.rs#L30 "MAX_DOC")).

The host keys sign `SHA-512("nsh/1 host-sig\0" || TH(HOST_PROOF without its signatures))`
([`proof.rs:43`](../../userland/nsh_client/src/client/proof.rs#L43 "HostSig")).
The signed bytes are every field before `signature` ([`host_proof.rs:58`](../../userland/nsh_wire/src/host_proof.rs#L58 "before_sig")). The client verifies
both halves before any other check of the host ([`proof.rs:44-45`](../../userland/nsh_client/src/client/proof.rs#L44-L45 "verify")). A failure is answered
`ABORT(POLICY)` ([`userland/nsh_client/src/client/end.rs:31`](../../userland/nsh_client/src/client/end.rs#L31 "Policy")).

Implemented in: [`userland/nsh_wire/src/host_proof.rs:47`](../../userland/nsh_wire/src/host_proof.rs#L47 "parse"), [`userland/nsh_client/src/client/proof.rs:42`](../../userland/nsh_client/src/client/proof.rs#L42 "HostProof"), [`userland/nsh_attest/src/evidence_verify.rs:17`](../../userland/nsh_attest/src/evidence_verify.rs#L17 "HOST_PROOF"), [`src/security/attest_registry/order.rs:39`](../../src/security/attest_registry/order.rs#L39 "sorted_order").

## USER_AUTH

The client proof of the user. Sealed with `c2s_hs` ([`hello.rs:43`](../../userland/nsh_client/src/client/hello.rs#L43 "Sealer")). It is sent only
after the client has accepted the host ([`proof.rs:54-58`](../../userland/nsh_client/src/client/proof.rs#L54-L58 "host_check")).

| Field | Size |
|---|---|
| user key | `HybridPublic`, 1984 ([`user_auth.rs:64`](../../userland/nsh_wire/src/user_auth.rs#L64 "HybridPublic")) |
| grant | `bytes16(1..12 516)`, an `nsh-grant/1` base grant ([nsh-v1-roles-formats.md](nsh-v1-roles-formats.md), [`user_auth.rs:65`](../../userland/nsh_wire/src/user_auth.rs#L65 "MAX_GRANT")) |
| signature | `HybridSig`, 3373 ([`user_auth.rs:69`](../../userland/nsh_wire/src/user_auth.rs#L69 "HybridSig")) |

- The grant must be a base grant. An escalation grant here is refused
  (`PROTOCOL`) ([`user_auth.rs:66-67`](../../userland/nsh_wire/src/user_auth.rs#L66-L67 "Base")).
- `MAX_GRANT` = 12 516: every list full and every name at its cap ([`user_auth.rs:29-42`](../../userland/nsh_wire/src/user_auth.rs#L29-L42 "MAX_GRANT")).
- The user key signs `SHA-512("nsh/1 user-sig\0" || TH(USER_AUTH without its signatures))`
  ([`user.rs:38`](../../userland/nsh_client/src/client/user.rs#L38 "UserSig")).
  The transcript at that point holds the accepted `HOST_PROOF` ([`proof.rs:57`](../../userland/nsh_client/src/client/proof.rs#L57 "HostProof")).
- Before it connects, the client checks that the grant parses, is a base
  grant, and names its own key as `subject` ([`grant.rs:26-35`](../../userland/nsh_client/src/client/grant.rs#L26-L35 "check"), [`new.rs:43`](../../userland/nsh_client/src/client/new.rs#L43 "check")). Before it seals `USER_AUTH`,
  it reads the body back with the server parser ([`user.rs:42`](../../userland/nsh_client/src/client/user.rs#L42 "UserAuth")).

Implemented in: [`userland/nsh_wire/src/user_auth.rs:62`](../../userland/nsh_wire/src/user_auth.rs#L62 "parse"), [`userland/nsh_client/src/client/user.rs:30`](../../userland/nsh_client/src/client/user.rs#L30 "user_auth"), [`userland/nsh_client/src/client/grant.rs:26`](../../userland/nsh_client/src/client/grant.rs#L26 "check").
