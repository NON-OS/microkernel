# nsh/1 enrolment: the split of the steps and enrolment

This page covers how the client splits the attestation steps and how a machine is enrolled.

## How the client splits the steps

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
- `NonosAttester` (feature `nonos`) is `nsh_attest` as the
  attester of the client. It runs steps 1, 2, 3, 5 (release, log, PCR 14), 6 and 7, in
  that order, against the releases of the fleet. It runs step 7 only when
  registry entries are given. It does not run step 8.

Implemented in: `userland/nsh_client/src/attest.rs`, `userland/nsh_client/src/host_check.rs`, `userland/nsh_client/src/nonos.rs`.

## Enrolment

A machine is enrolled by the fleet operator with `nsh-enrol`, on the
machine of the operator itself.

1. **keygen.** A new enrolment authority key: `authority.secret` (mode
   0600) and `authority.public` (1984 bytes, Ed25519 then ML-DSA-65). The
   tool prints the key id.
2. **challenge.** A fresh 32-byte nonce and the enrolment challenge for
   the machine host keys:
   `SHA-256("nsh-enrol challenge\0" || nonce || H(host keys))`.
   The machine is asked for a `NONOSATT` version 6 document over it.
3. **body.** From the document, the nonce, the AK, the host keys, the host
   name, the fleet id, the release loader digests, the expected boot
   applications, a validity of 1 to 3650 days and the public key of the
   authority, the tool makes every field of the certificate before `sig`. It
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
   while it has not run out, and only if its `authority` is the id of this key.
   Both halves sign `SHA-512("nsh/1 enrol\0" || body)`. The certificate is
   then parsed and verified as the client will, shown, and written.
5. **show** and **inspect** check and describe a certificate or a document.

- The tool does not show that the AK lives in the machine TPM. That is
  the job of the registrar: MakeCredential to the machine EK, answered by
  `src/security/tpm/enroll` (`activate_credential`).
- A file is written whole or not at all, and never over an existing one.

Implemented in: `tools/nsh-enrol/src/`, `tools/nsh-enrol/README.md`.
