# nsh/1

nsh/1 gives an operator a shell on a NØNOS machine. The client proves the
machine before it proves the user. No credential leaves the client until
the host has passed every check ([`nsh_client/src/client/proof.rs:43-58`](../../userland/nsh_client/src/client/proof.rs#L43-L58 "signed")).

The parts:

- [nsh-v1-wire.md](nsh-v1-wire.md): framing, the handshake frames, keys.
- [nsh-v1-wire-session.md](nsh-v1-wire-session.md): the session frames and reason codes.
- [nsh-v1-attest.md](nsh-v1-attest.md): how the client checks a host.
- [nonosatt-v6.md](nonosatt-v6.md): the attestation document.
- [nsh-v1-roles.md](nsh-v1-roles.md): grants, the role table, the server checks.
- [nsh-v1-record.md](nsh-v1-record.md): the session record.
- [nsh-v1-refusals.md](nsh-v1-refusals.md): every refusal and what each side is told.

## Roles

| Party | What it is | What it holds |
|---|---|---|
| Host | An attested NØNOS machine that serves nsh. | A hybrid host key pair, an enrolment certificate (`nsh-enrol/1`) signed by the enrolment authority of the fleet, a TPM attestation key, a signed role table (`nsh-policy/1`) and a signed revocation list (`nsh-revoke/1`) ([`capsule_nsh_front/src/unready.rs:34-38`](../../userland/capsule_nsh_front/src/unready.rs#L34-L38 "NoTpm")). |
| Client | The machine of the operator. | A client policy: the fleet id, the enrolment authorities' keys, the accepted releases and the withdrawn enrolments ([`nsh_attest/src/policy/file/encode.rs:44-54`](../../userland/nsh_attest/src/policy/file/encode.rs#L44-L54 "Contents")). |
| User | A person who logs in through the client. | A hybrid user key pair and a base role grant (`nsh-grant/1`) for that key; optionally escalation grants ([`nsh_roles/src/check/login.rs:36-40`](../../userland/nsh_roles/src/check/login.rs#L36-L40 "subject")). |

- The client checks the host before it sends any credential: the
  signature of the host over the transcript, the attestation document for this
  challenge of the handshake, the enrolment certificate, and the firmware PCRs
  ([`nsh_client/src/client/proof.rs:43-55`](../../userland/nsh_client/src/client/proof.rs#L43-L55 "signed"), [`nsh_client/src/host_check.rs:43-57`](../../userland/nsh_client/src/host_check.rs#L43-L57 "challenge")).
  A host that fails is told `ABORT(POLICY)` ([`nsh_client/src/client/end.rs:31`](../../userland/nsh_client/src/client/end.rs#L31 "Policy")).
- The user logs in with a base grant issued by a role authority the
  role table of the host lists, and signs the transcript with the key the grant names
  ([`nsh_roles/src/check/login.rs:35-40`](../../userland/nsh_roles/src/check/login.rs#L35-L40 "issuer")).
- An escalation grant adds capabilities for at most one hour, under the
  base grant, with the approvals the role demands
  ([`nsh_roles/src/check/escalate.rs:43-48`](../../userland/nsh_roles/src/check/escalate.rs#L43-L48 "parent"), [`nsh_roles/src/check/escalate.rs:57`](../../userland/nsh_roles/src/check/escalate.rs#L57 "check_approvals"),
  [`nsh_roles/src/check/approvals.rs:31`](../../userland/nsh_roles/src/check/approvals.rs#L31 "MAX_ESCALATION_MS")).
- The host keeps a signed record of the session and sends it to the client
  before it closes ([`nsh_server/src/server/exit.rs:57-59`](../../userland/nsh_server/src/server/exit.rs#L57-L59 "send_record")).

## Handshake order

There is one order. Each side admits only the frames its stage allows
([nsh-v1-wire-session.md](nsh-v1-wire-session.md), "What each side may receive").

| # | Direction | Frame | Protection | Effect |
|---|---|---|---|---|
| 1 | client to server | `CLIENT_HELLO` | plaintext | Carries a fresh X-Wing encapsulation key ([`nsh_crypto/src/kem.rs:36-41`](../../userland/nsh_crypto/src/kem.rs#L36-L41 "new")). |
| 2 | server to client | `SERVER_HELLO`, or `ABORT` (`VERSION`, `BUSY`, `UNATTESTED` or `UNENROLLED`) | plaintext | Carries the X-Wing ciphertext. Both sides derive the handshake keys under `TH(SERVER_HELLO)` ([`nsh_crypto/src/schedule.rs:40-41`](../../userland/nsh_crypto/src/schedule.rs#L40-L41 "handshake_keys")). |
| 3 | server to client | `HOST_PROOF` | handshake keys | Host keys, enrolment certificate, attestation document, registry entries, host signature ([`nsh_wire/src/host_proof.rs:36-41`](../../userland/nsh_wire/src/host_proof.rs#L36-L41 "HostProof")). |
| 4 | client | (check) | | The client checks the host ([nsh-v1-attest.md](nsh-v1-attest.md)). A refusal is answered `ABORT(POLICY)`. |
| 5 | client to server | `USER_AUTH` | handshake keys | User public key, base grant, user signature over the transcript ([`nsh_wire/src/user_auth.rs:50`](../../userland/nsh_wire/src/user_auth.rs#L50 "MAX_USER_AUTH")). |
| 6 | server to client | `AUTH_OK` or `AUTH_REFUSED` | handshake keys | `AUTH_OK` ends the handshake. Both sides derive the session keys under `TH(AUTH_OK)` ([`nsh_crypto/src/schedule.rs:46-47`](../../userland/nsh_crypto/src/schedule.rs#L46-L47 "session_keys")). |
| 7 | both | session frames | session keys, padded | `INPUT`, `OUTPUT`, `WINDOW`, `SIGNAL`, `KEEPALIVE`, `ESCALATE`, `ESCALATE_RESULT`. |
| 8 | server to client | `EXIT`, `RECORD` parts, `CLOSE` | session keys | The ending order ([nsh-v1-wire-session.md](nsh-v1-wire-session.md)). |

Either side may send `ABORT` where the receiving stage admits it. After a
frame fails to open, the receiver opens no later frame; the client ends
the session without answering it ([`nsh_client/src/client/send.rs:57`](../../userland/nsh_client/src/client/send.rs#L57 "Open"),
[`nsh_client/src/client/end.rs:29-34`](../../userland/nsh_client/src/client/end.rs#L29-L34 "told"), [`nsh_client/src/client/feed.rs:32`](../../userland/nsh_client/src/client/feed.rs#L32 "Ended")).

Implemented in: [`nsh_wire/src/expect.rs:63`](../../userland/nsh_wire/src/expect.rs#L63 "admits").

## The hybrid suite

Suite 1 is the only suite ([`nsh_wire/src/hello.rs:32`](../../userland/nsh_wire/src/hello.rs#L32 "SUITE")).

| Purpose | Algorithm | Sizes |
|---|---|---|
| Key exchange | X-Wing KEM (X25519 + ML-KEM-768), `x-wing` crate 0.1.0 ([`nsh_crypto/Cargo.toml:37`](../../userland/nsh_crypto/Cargo.toml#L37 "x-wing")) | encapsulation key 1216, ciphertext 1120 ([`nsh_wire/src/hello.rs:34-35`](../../userland/nsh_wire/src/hello.rs#L34-L35 "XWING_EK_LEN")), shared secret 32, client seed 32, encapsulation randomness 64 bytes ([`nsh_crypto/src/kem.rs:36`](../../userland/nsh_crypto/src/kem.rs#L36 "seed"), [`nsh_crypto/src/kem.rs:56-57`](../../userland/nsh_crypto/src/kem.rs#L56-L57 "rand")) |
| Signatures | Ed25519 and ML-DSA-65 over the same 64-byte digest | public key 32 + 1952 = 1984; signature 64 + 3309 = 3373 bytes ([`nsh_wire/src/keys.rs:23-28`](../../userland/nsh_wire/src/keys.rs#L23-L28 "ED_PUBLIC_LEN")) |
| Transcript, digests, key schedule | SHA-512, HMAC-SHA-512, HKDF-SHA-512 | 64 ([`nsh_crypto/src/transcript.rs:23`](../../userland/nsh_crypto/src/transcript.rs#L23 "sha512"), [`nsh_crypto/src/schedule.rs:25`](../../userland/nsh_crypto/src/schedule.rs#L25 "hkdf512_expand")) |
| Key id, attestation challenge | SHA-256 | 32 ([`nsh_roles/src/hybrid.rs:42-43`](../../userland/nsh_roles/src/hybrid.rs#L42-L43 "key_id"), [`nsh_crypto/src/challenge.rs:23-24`](../../userland/nsh_crypto/src/challenge.rs#L23-L24 "attest_challenge")) |
| Sealed frames | ChaCha20-Poly1305 | key 32, nonce 12, tag 16 ([`nsh_crypto/src/sealer.rs:29`](../../userland/nsh_crypto/src/sealer.rs#L29 "Secret"), [`nonos_seal/src/seal.rs:27-28`](../../userland/nonos_seal/src/seal.rs#L27-L28 "NONCE_LEN")) |

- A hybrid public key is the Ed25519 key, then the ML-DSA-65 key
  ([`nsh_wire/src/keys.rs:47-48`](../../userland/nsh_wire/src/keys.rs#L47-L48 "read")).
- A hybrid signature is the Ed25519 signature, then the ML-DSA-65 signature
  ([`nsh_wire/src/keys.rs:58-59`](../../userland/nsh_wire/src/keys.rs#L58-L59 "read")).
- Both halves are always present and both must verify. A signature with
  one good half is refused ([`nsh_client/src/hybrid.rs:37-43`](../../userland/nsh_client/src/hybrid.rs#L37-L43 "ed_ok"),
  [`nsh_roles/src/hybrid.rs:50-53`](../../userland/nsh_roles/src/hybrid.rs#L50-L53 "verify")).
- A key id is SHA-256 of the hybrid public key (Ed25519 key, then ML-DSA-65
  key). Grants, certificates and tables name keys by key id
  ([`nsh_roles/src/hybrid.rs:42-45`](../../userland/nsh_roles/src/hybrid.rs#L42-L45 "key_id")).
- A key digest is SHA-512 of the hybrid public key in the same order. The
  `subject` of a grant and the `host_keys` of a certificate are key digests
  ([`nsh_crypto/src/challenge.rs:31-37`](../../userland/nsh_crypto/src/challenge.rs#L31-L37 "subject")).

## Versions

| Field | Value |
|---|---|
| Magic | `NSH1` ([`nsh_wire/src/hello.rs:26`](../../userland/nsh_wire/src/hello.rs#L26 "MAGIC")) |
| `VERSION` | 3 ([`nsh_wire/src/hello.rs:31`](../../userland/nsh_wire/src/hello.rs#L31 "VERSION")) |
| `SUITE` | 1 ([`nsh_wire/src/hello.rs:32`](../../userland/nsh_wire/src/hello.rs#L32 "SUITE")) |

- Version 3 pads every session frame to a fixed bucket and adds
  `KEEPALIVE`, with the client and server pacing what they send
  ([nsh-v1-wire-pace.md](nsh-v1-wire-pace.md)). A version 2 peer is told
  `VERSION` at the hello ([`nsh_wire/src/hello.rs:28-31`](../../userland/nsh_wire/src/hello.rs#L28-L31 "KEEPALIVE")).
- Version 2 sets the handshake cap (`AUTH_CAP`) to 1152 KiB, because
  `HOST_PROOF` carries an attestation document with up to 1 MiB of event
  log ([`nsh_wire/src/limits.rs:32`](../../userland/nsh_wire/src/limits.rs#L32 "AUTH_CAP")). A version 1 peer is told `VERSION` at the
  hello, before any proof is sent.
- The version of a hello and suite are judged before its size. A peer that
  speaks another version is told `VERSION`, whatever size its hello is
  ([`nsh_wire/src/hello_preamble.rs:27-28`](../../userland/nsh_wire/src/hello_preamble.rs#L27-L28 "VERSION")).
- Bodies inside frames carry their own versions: `nsh-enrol/1`,
  `nsh-grant/1`, `nsh-record/1`, `nsh-ckpt/1`, `nsh-policy/1`,
  `nsh-revoke/1`, and the boot applications section of `nsh-enrol/1`. A
  body version the reader does not know is refused as `PROTOCOL`. Only
  the version of a hello is answered with `VERSION`
  ([`nsh_wire/src/reader.rs:59`](../../userland/nsh_wire/src/reader.rs#L59 "BodyVersion"), [`nsh_wire/src/error.rs:37-39`](../../userland/nsh_wire/src/error.rs#L37-L39 "PROTOCOL")).
- Version 1 of the sealed-frame layer does not rekey. A direction that
  reaches its limit of 2^32 frames or 2^32 sealed bytes ends the session
  ([`nsh_crypto/src/sealer.rs:21`](../../userland/nsh_crypto/src/sealer.rs#L21 "rekey"), [`nsh_crypto/src/count.rs:23-24`](../../userland/nsh_crypto/src/count.rs#L23-L24 "MAX_SEALED_FRAMES")).
