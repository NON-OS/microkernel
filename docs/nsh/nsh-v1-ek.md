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

## The EK public area

The registrar takes the EK as the TPM2B_PUBLIC the TPM returns, and
accepts exactly the TCG EK Credential Profile 2.0 template L-1 (RSA 2048)
or L-2 (ECC NIST P-256): type, name algorithm SHA-256, object attributes
`0x000300B2`, PolicyA, AES-128-CFB, a null scheme, 2048 bits with the
default exponent or the P-256 curve with a null KDF, then the key. Any
other object is refused, so the credential is made only to a key the TPM
derived from its endorsement seed under that template.

Implemented in: `userland/nsh_ek/src/public.rs`.

## The EK chain

| Check | Refusal |
|---|---|
| The EK certificate and every intermediate parse (X.509 version 3, one signature algorithm inside and outside, no unknown critical extension). | `Cert` |
| The key the certificate carries is the EK: the same modulus with exponent 65537, or the same P-256 point. | `Key` |
| The certificate is signed by a pinned root, or by an intermediate that is, through at most two intermediates. | `Chain` |

- Signatures read: RSASSA-PKCS1-v1_5 with SHA-256, RSASSA-PSS with
  SHA-384, and ECDSA with SHA-256 or SHA-384 over P-256 or P-384.
- An EK certificate has an empty subject and names the TPM in a critical
  subjectAltName, which the reader accepts.
- The intermediates come with the request. The registrar fetches them
  from the AIA URL in the EK certificate. They are trusted only once a
  pinned root has signed them.

Implemented in: `userland/nsh_ek/src/chain.rs`,
`userland/nsh_cvm/src/x509/`.

### The pinned roots

| Root | Served at |
|---|---|
| Infineon OPTIGA(TM) RSA Root CA | `pki.infineon.com/OptigaRsaRootCA/OptigaRsaRootCA.crt` |
| Infineon OPTIGA(TM) ECC Root CA | `pki.infineon.com/OptigaEccRootCA/OptigaEccRootCA.crt` |
| AMD fTPM (AMDTPM) | `ftpm.amd.com/pki/aia/264D39A23CEB5D5B49D610044EEBD121` |

Their fingerprints are in `userland/nsh_ek_proofs/vectors/SOURCES.md`.
A TPM from any other vendor is refused at `Chain`. STMicroelectronics,
Nuvoton and Intel PTT are not pinned: the STMicroelectronics root served
at the URL tried is not self-signed, the Nuvoton file does not parse as a
certificate, and Intel PTT certifies its EKs online through its On-Die CA.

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
pinned root as above. The command then draws a 32-byte credential and 64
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
  It does not yet activate a credential the operator returns, and `body`
  takes the AK as `--ak` without requiring the `activated` step.
