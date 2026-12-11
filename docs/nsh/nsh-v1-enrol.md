# nsh/1 enrolment and the client policy

How a host is enrolled, the policy the client holds, and how the client splits
the checks of [nsh-v1-attest.md](nsh-v1-attest.md) between its parts.

## nsh-enrol/1

The enrolment certificate: the enrolment authority of the fleet states that
this TPM attestation key, these host keys, this host name, these firmware
PCRs and these boot applications belong together, until `not_after_ms`.
All integers are little-endian.

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHE` |
| version | `u16` | 1 |
| reserved | 2 | zero |
| `fleet_id` | 16 | not all zeros |
| `host` | `bytes8(1..253)` | host name shape |
| `ak_public` | 64 | the P-256 AK of the quote, x then y |
| `host_keys` | 64 | `H(host keys)`: SHA-512 of the host `HybridPublic` |
| `pcr0` | 32 | SHA-256 bank |
| `pcr1` | 32 | |
| `pcr2` | 32 | |
| `pcr7` | 32 | |
| boot apps version | `u8` | 1 |
| boot apps count | `u8` | 0 to 8 |
| boot apps | count × 32 | SHA-256 Authenticode digests, none all zeros, none twice, in the order they ran |
| `not_after_ms` | `u64` | |
| `authority` | 32 | key id of the enrolment authority |
| `sig` | `HybridSig`, 3373 | |

- The signed bytes are every field before `sig`. The authority signs
  `SHA-512("nsh/1 enrol\0" || signed bytes)` with both halves.
- The boot applications section carries its own version. A client that
  does not know a later version refuses the certificate rather than
  misreading it.
- The largest certificate is 4205 bytes.
- A revocation names a certificate by SHA-512 of all its bytes.

Implemented in: `userland/nsh_wire/src/enrol.rs`, `userland/nsh_wire/src/enrol_parse.rs`, `userland/nsh_wire/src/enrol/boot.rs`, `tools/nsh-enrol/src/encode.rs`.

## The client policy

The client holds `nsh-client-policy/1`. Once its signature has been
checked it gives:

| Item | Rule |
|---|---|
| `fleet_id` | 16 bytes, not all zeros |
| enrolment authorities | 1 to 16 hybrid public keys, none twice (by key id) |
| accepted releases | 1 to 64; each has a version, PCR 8, PCR 9, loader digest, `nsh.front` measurement and network set (0 to 32 measurements of the network stack of the release, each once, never the front), none all zeros; no two share a PCR 9 |
| revoked enrolments | 0 to 65 536 SHA-512 certificate digests |

A policy that could never admit a host, or could admit an unmeasured one,
is refused before use.

> **Not settled by the code:** the `nsh-client-policy/1` file. The code
> defines the policy contents once read and checked. It does not define
> the byte layout of the file, its signer or its signature label.

Implemented in: `userland/nsh_attest/src/policy/`, `userland/nsh_client/src/policy.rs`.

## The client split of the steps

`nsh_client` takes the attestation check through its `Attester`
interface. In go the document, the challenge of this handshake, the registry
entries and the enrolment certificate as sent, not yet checked. Out come
the AK, the quoted PCRs 0, 1, 2 and 7, and the offset of the challenge in
the document, or a refusal.

- The attester performs steps 1, 2, 3, the release, log and PCR 14 parts
  of step 5, 6, 7, and 8 when the policy asks. It reads the certificate
  only for its boot applications: the ones PCR 4 may hold besides the
  loader.
- The client then reads the challenge from the document at the offset
  given and compares it itself, so an attester cannot echo back the
  challenge it was handed.
- The client performs step 4 and the firmware half of step 5 itself, in
  that order, including the signature of the certificate.
- The same check serves the offline record checker, with no registry
  entries, no typed host name and no clock.
- `NonosAttester` (feature `nonos`) is `nsh_attest` as the client
  attester. It runs steps 1, 2, 3, 5 (release, log, PCR 14), 6 and 7, in
  that order, against the releases of the fleet. It runs step 7 only when
  registry entries are given. It does not run step 8.

Implemented in: `userland/nsh_client/src/attest.rs`, `userland/nsh_client/src/host_check.rs`, `userland/nsh_client/src/nonos.rs`.

## Enrolment

A machine is enrolled by the fleet operator with `nsh-enrol`, on the
the machine of the operator.

1. **keygen.** A new enrolment authority key: `authority.secret` (mode
   0600) and `authority.public` (1984 bytes, Ed25519 then ML-DSA-65). The
   tool prints the key id.
2. **challenge.** A fresh 32-byte nonce and the enrolment challenge for
   the host of the machine keys:
   `SHA-256("nsh-enrol challenge\0" || nonce || H(host keys))`.
   The machine is asked for a `NONOSATT` version 6 document over it.
3. **body.** From the document, the nonce, the AK, the host keys, the host
   name, the fleet id, the release loader digests, the expected boot
   applications, a validity of 1 to 3650 days and the authority public
   key, the tool makes every field of the certificate before `sig`. It
   refuses unless:
   - the document parses as version 6, answers the enrolment challenge,
     its quote passes step 3, and its log replays to PCRs 0, 1, 2, 4, 7
     and 14;
   - the AK of the document is the one given, the AK the registrar activated;
   - exactly one of the given release loaders is in PCR 4;
   - every other PCR 4 application is one the operator expects and is not
     all zeros; these become the boot applications, each once, in the
     order they ran, at most 8;
   - the host name has the host shape, the fleet id is not all zeros, and
     `not_after_ms` is in the future.

   PCRs 0, 1, 2 and 7 are taken from the document. `authority` is the key
   id of the public key of the authority. The body is shown with its SHA-256.
4. **sign.** Only the body whose SHA-256 is given as `--expect`, only
   while it has not run out, and only if its `authority` is this key id.
   Both halves sign `SHA-512("nsh/1 enrol\0" || body)`. The certificate is
   then parsed and verified as the client will, shown, and written.
5. **show** and **inspect** check and describe a certificate or a document.

- The tool does not show that the AK lives in the TPM of the machine. That is
  the job of the registrar: MakeCredential to the EK of the machine, answered by
  `src/security/tpm/enroll` (`activate_credential`).
- A file is written whole or not at all, and never over an existing one.

Implemented in: `tools/nsh-enrol/src/`, `tools/nsh-enrol/README.md`.
