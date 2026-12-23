# nsh/1 enrolment: credential activation

This page covers MakeCredential, what has been run against it, the registrar commands, and the state of the system.

## MakeCredential

To an EK public key, for an AK name (`TPM_ALG_SHA256 || SHA-256(TPMT_PUBLIC)`)
and a credential of 1 to 32 bytes (TPM 2.0 Part 1, 24.4):

| Step | RSA EK | ECC EK |
|---|---|---|
| seed | 32 random bytes | `KDFe(SHA-256, Z, "IDENTITY", Qe.x, Qek.x, 256)`, `Z` the x of an ephemeral ECDH with the EK |
| encrypted secret | RSA-OAEP, SHA-256, label `IDENTITY\0`, of the seed | the ephemeral point `Qe` |
| symmetric key | `KDFa(SHA-256, seed, "STORAGE", name, "", 128)` | the same |
| encrypted identity | AES-128-CFB, zero IV, of the credential as a TPM2B | the same |
| integrity | `HMAC-SHA-256(KDFa(SHA-256, seed, "INTEGRITY", "", "", 256), encrypted identity \|\| name)` | the same |

The blob is the integrity as a TPM2B, then the encrypted identity. Every
random input comes from the caller: 64 bytes, the seed and the OAEP seed for
RSA, or the ephemeral scalar for ECC, drawn again when it is out of range.

Implemented in: `userland/nsh_ek/src/make.rs`,
`userland/nsh_ek/src/kdf.rs`, `userland/nsh_ek/src/oaep.rs`.

## What has been run

- The pinned roots sign themselves, and genuine Infineon RSA and ECC
  manufacturing CAs verify under their own roots and no other.
- An EK certificate from a software TPM passes for its own EK under its
  own CA, and is refused for another EK, under the vendor roots, and with
  one byte of its signature changed.
- KDFa and KDFe give values computed independently.
- Against a software TPM, a credential made by `nsh_ek` activates with
  `tpm2_activatecredential`, and with the kernel
  `activate_credential`, for both an RSA and an ECC EK; made for another
  AK name it does not activate.

## The registrar commands

```
nsh-enrol credential --ek-public F --ek-cert F [--ek-ca F ...] --ak-public F --out DIR
nsh-enrol activated --expect F --answer F
```

`credential` reads the EK public area and the AK public area, each a
TPM2B_PUBLIC as `TPM2_ReadPublic` returns it. The AK is accepted only in
the exact shape of the kernel AK template (`src/security/tpm/ak/template.rs`):
a restricted P-256 ECDSA signing key over SHA-256, attributes `0x00050072`,
no policy, both coordinates 32 bytes, nothing trailing. Its name is
`0x000B` then SHA-256 of its TPMT_PUBLIC. The EK certificate must reach a
pinned root ([the pinned roots](nsh-v1-ek-chain.md#the-pinned-roots)). The command then draws a 32-byte credential and 64
random bytes from the system, runs MakeCredential, and writes into a new
directory `credential.blob` and `credential.secret` for the machine, and
`credential.expect` (mode 0600) for the operator: `NSHX`, version 1, the
AK point, and SHA-256 of the credential. The credential itself is wiped
and never written.

`activated` prints the AK point, x then y in hex, the value `body --ak`
takes, only when the answer of the machine hashes to the digest in the
expect file; any other answer, of any length, is refused.

Implemented in: `tools/nsh-enrol/src/ak.rs`, `credential.rs`,
`cli/credential.rs`. Tests: `tools/nsh-enrol/tests/credential.rs` (a
credential made under the software TPM local CA as root, only that
credential accepted back, an EK under the vendor roots refused as
`Chain`, another EK as `Key`, every byte of the AK shape and every cut
refused) and `tests/cli_credential.rs` (nothing written for a refused EK;
only the credential prints the AK).

## State of the system

- No genuine vendor-issued EK certificate is among the vectors: the
  chain to the vendor roots is proved on genuine manufacturing CAs, and
  the EK end of it on a software TPM certificate.
- nsh.attest writes `ek.public`, `ek.cert` (when the TPM holds one) and
  `ak.public` beside the enrolment request under `/nonos/nsh`
  (`userland/capsule_nsh_attest/src/tpm_keys.rs`), through `MkEnroll`
  under the `Enrol` capability: every operation but `AkSign`
  (`src/syscall/microkernel/device_proof/enroll/request.rs`, `permitted`).
  It activates the `credential.blob` and `credential.secret` the operator
  puts there and writes `credential.answer`, once a boot for each pair
  ([`userland/capsule_nsh_attest/src/credential.rs:76`](../../userland/capsule_nsh_attest/src/credential.rs#L76 "step"), [`userland/capsule_nsh_attest/src/activation.rs:32`](../../userland/capsule_nsh_attest/src/activation.rs#L32 "tend")),
  proved against `credential` and `activated` with a stand-in TPM
  ([`userland/nsh_front_proofs/src/tests/credential.rs:42`](../../userland/nsh_front_proofs/src/tests/credential.rs#L42 "the_pair_the_registrar_made_is_answered_once_and_accepted_back")).
  The kernel activation is proved on a software TPM; the whole step on a
  booted machine is not yet recorded. `body` takes the AK as `--ak`
  without requiring the `activated` step.
