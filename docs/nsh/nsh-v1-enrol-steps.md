# nsh/1 enrolment: the split of the steps and enrolment

This page covers how the client splits the attestation steps and how a machine is enrolled.

## How the client splits the steps

`nsh_client` takes the attestation check through its `Attester`
interface ([`userland/nsh_client/src/attest.rs:71`](../../userland/nsh_client/src/attest.rs#L71 "Attester")). In go the document, the challenge of this handshake, the registry
entries and the enrolment certificate as sent, not yet checked. Out come
the AK, the quoted PCRs 0, 1, 2 and 7, and the offset of the challenge in
the document, or a refusal ([`userland/nsh_client/src/nonos.rs:57`](../../userland/nsh_client/src/nonos.rs#L57 "Quoted")).

- The attester performs steps 1, 2, 3, the release, log and PCR 14 parts
  of step 5, 6, 7, and 8 when the policy asks. It reads the certificate
  only for its boot applications: the ones PCR 4 may hold besides the
  loader ([`userland/nsh_client/src/attest.rs:73`](../../userland/nsh_client/src/attest.rs#L73 "enrol")).
- The client then reads the challenge from the document at the offset
  given and compares it itself, so an attester cannot echo back the
  challenge it was handed ([`userland/nsh_client/src/host_check.rs:46`](../../userland/nsh_client/src/host_check.rs#L46 "in_doc")).
- The client performs step 4 and the firmware half of step 5 itself, in
  that order, including the signature of the certificate
  ([`userland/nsh_client/src/host_check.rs:53`](../../userland/nsh_client/src/host_check.rs#L53 "enrol_check"), [`userland/nsh_client/src/host_check.rs:57`](../../userland/nsh_client/src/host_check.rs#L57 "FirmwarePcrs")).
- The same check serves the offline record checker, with no registry
  entries, no typed host name and no clock ([`userland/nsh_client/src/host_check.rs:37`](../../userland/nsh_client/src/host_check.rs#L37 "check")).
- `NonosAttester` (feature `nonos`, [`userland/nsh_client/src/lib.rs:48`](../../userland/nsh_client/src/lib.rs#L48 "nonos")) is `nsh_attest` as the
  attester of the client. It runs steps 1, 2, 3, 5 (release, log, PCR 14), 6 and 7, in
  that order, against the releases of the fleet. It runs step 7 only when
  registry entries are given. It does not run step 8
  ([`userland/nsh_client/src/nonos.rs:36`](../../userland/nsh_client/src/nonos.rs#L36 "check")).

## Enrolment

A machine is enrolled by the fleet operator with `nsh-enrol`, on the
machine of the operator itself. The commands are listed in
[`tools/nsh-enrol/src/cli/mod.rs:19`](../../tools/nsh-enrol/src/cli/mod.rs#L19 "keygen").

1. **keygen.** A new enrolment authority key: `authority.secret` (mode
   0600) and `authority.public` (1984 bytes, Ed25519 then ML-DSA-65,
   [`tools/nsh-enrol/src/keys.rs:33`](../../tools/nsh-enrol/src/keys.rs#L33 "PUBLIC_FILE_LEN")). The
   tool prints the key id ([`tools/nsh-enrol/src/cli/keygen.rs:33`](../../tools/nsh-enrol/src/cli/keygen.rs#L33 "write_new"), [`tools/nsh-enrol/src/cli/keygen.rs:37`](../../tools/nsh-enrol/src/cli/keygen.rs#L37 "println")).
2. **challenge.** A fresh 32-byte nonce and the enrolment challenge for
   the machine host keys:
   `SHA-256("nsh-enrol challenge\0" || nonce || H(host keys))`.
   The machine is asked for a `NONOSATT` version 6 document over it
   ([`tools/nsh-enrol/src/challenge.rs:26`](../../tools/nsh-enrol/src/challenge.rs#L26 "LABEL"), [`tools/nsh-enrol/src/cli/challenge.rs:29`](../../tools/nsh-enrol/src/cli/challenge.rs#L29 "nonce")).
3. **body.** From the document, the nonce, the credential expect file and
   the answer of the machine, the host keys, the host name, the fleet id, the release loader digests, the expected boot
   applications, a validity of 1 to 3650 days
   ([`tools/nsh-enrol/src/cli/make.rs:42`](../../tools/nsh-enrol/src/cli/make.rs#L42 "days")) and the public key of the
   authority, the tool makes every field of the certificate before `sig`
   ([`tools/nsh-enrol/src/body.rs:26`](../../tools/nsh-enrol/src/body.rs#L26 "body")). It refuses unless:
   - the document parses as version 6, answers the enrolment challenge,
     its quote passes step 3, and its log replays to PCRs 0, 1, 2, 4, 7
     and 14 ([`tools/nsh-enrol/src/check.rs:29`](../../tools/nsh-enrol/src/check.rs#L29 "checked"));
   - the answer of the machine is the credential the expect file was made
     with (`nsh-enrol credential`, answered by nsh.attest;
     [`tools/nsh-enrol/src/cli/make.rs:33`](../../tools/nsh-enrol/src/cli/make.rs#L33 "activated")), and the AK of
     the document is the AK that file names
     ([`tools/nsh-enrol/src/body.rs:29`](../../tools/nsh-enrol/src/body.rs#L29 "Ak"));
   - exactly one of the given release loaders is in PCR 4
     ([`tools/nsh-enrol/src/boot.rs:35`](../../tools/nsh-enrol/src/boot.rs#L35 "seen"));
   - every other PCR 4 application is one the operator expects and is not
     all zeros; these become the boot applications, each once, in the
     order they ran, at most 8 ([`tools/nsh-enrol/src/boot.rs:27`](../../tools/nsh-enrol/src/boot.rs#L27 "applications"));
   - the host name has the host shape, the fleet id is not all zeros, and
     `not_after_ms` is in the future ([`tools/nsh-enrol/src/body.rs:32`](../../tools/nsh-enrol/src/body.rs#L32 "names")).

   PCRs 0, 1, 2 and 7 are taken from the document ([`tools/nsh-enrol/src/body.rs:40`](../../tools/nsh-enrol/src/body.rs#L40 "ENROLLED_PCRS")). `authority` is the key
   id of the public key of the authority. The body is shown with its SHA-256
   ([`tools/nsh-enrol/src/cli/make.rs:63`](../../tools/nsh-enrol/src/cli/make.rs#L63 "println")).
4. **sign.** Only the body whose SHA-256 is given as `--expect`, only
   while it has not run out, and only if its `authority` is the id of this key
   ([`tools/nsh-enrol/src/cli/sign.rs:28`](../../tools/nsh-enrol/src/cli/sign.rs#L28 "expect"), [`tools/nsh-enrol/src/sign.rs:29`](../../tools/nsh-enrol/src/sign.rs#L29 "sign")).
   Both halves sign `SHA-512("nsh/1 enrol\0" || body)`. The certificate is
   then parsed and verified as the client will, shown, and written
   ([`tools/nsh-enrol/src/sign.rs:45`](../../tools/nsh-enrol/src/sign.rs#L45 "verify")).
5. **show** and **inspect** check and describe a certificate or a document
   ([`tools/nsh-enrol/src/cli/mod.rs:29`](../../tools/nsh-enrol/src/cli/mod.rs#L29 "show")).

- The tool does not show that the AK lives in the machine TPM. That is
  the job of the registrar: MakeCredential to the machine EK, answered by
  `src/security/tpm/enroll` ([`src/security/tpm/enroll/activate_call.rs:40`](../../src/security/tpm/enroll/activate_call.rs#L40 "activate_credential")).
- A file is written whole or not at all, and never over an existing one
  ([`tools/nsh-enrol/src/files.rs:36`](../../tools/nsh-enrol/src/files.rs#L36 "write_new")). The tool is described in
  [`tools/nsh-enrol/README.md`](../../tools/nsh-enrol/README.md).
