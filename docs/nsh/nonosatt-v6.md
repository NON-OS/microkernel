# NONOSATT version 6

The attestation document a NØNOS kernel produces to answer "what is this
machine running", signed by its TPM. nsh/1 carries it in `HOST_PROOF`. The
client reads it in step 1 of [nsh-v1-attest.md](nsh-v1-attest.md).

- Big-endian throughout, to match the TPM structures it carries.
- Every variable field is length-prefixed with a `u32`.
- A reader that does not recognise the version must refuse the document.
  nsh/1 reads version 6 only. Version 5 had no release set; versions 3
  and 4 quote PCRs 0, 1, 2 and 7 alone, which names the firmware and not
  the NØNOS chain.

Implemented in: `src/security/attest_doc/document.rs`, `src/security/attest_doc/document_consts.rs`, `userland/nsh_attest/src/consts.rs`.

## Parts

- [The layout, the field meanings and the quoted PCRs](nonosatt-v6-layout.md)
- [The binding, the release set and how the kernel produces a document](nonosatt-v6-binding.md)
- [The event log, PCR 14 and the registry entries](nonosatt-v6-event-log.md)
