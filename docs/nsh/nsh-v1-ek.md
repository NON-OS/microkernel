# nsh/1 enrolment: the EK chain and credential activation

Enrolment binds a machine to its TPM attestation key (AK). Until the AK is
shown to live in a genuine TPM, an enrolment is only as good as the path
the request travelled: anyone on that path, or a provider running a
software TPM, could answer with an AK of its own
([nsh-v1-trust-modes.md](nsh-v1-trust-modes.md), mode A). Two checks close
that gap:

1. **The EK chain.** The TPM endorsement key (EK) comes with a certificate
   its manufacturer issued. The registrar checks it to a TPM vendor root it
   pins, and checks that the certified key is exactly the EK the TPM
   returned.
2. **Credential activation.** The registrar makes a credential to that EK
   for the AK name (TPM2_MakeCredential). Only the TPM that holds the EK,
   with that AK loaded, recovers the secret inside
   (TPM2_ActivateCredential), so a machine that returns it proves the AK is
   in that TPM.

Implemented in: `userland/nsh_ek`. Proofs: `userland/nsh_ek_proofs`, and
`userland/tpm_enroll_proofs` (`nsh_ek_tests`), which activates the
credential with the kernel on a software TPM.

## Parts

- [The EK public area, the EK chain and the pinned roots](nsh-v1-ek-chain.md)
- [MakeCredential, what has been run, the registrar commands and the state of the system](nsh-v1-ek-activation.md)
