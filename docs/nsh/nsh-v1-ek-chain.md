# nsh/1 enrolment: the EK public area and chain

This page covers the EK public area, the certificate chain behind it, and the roots the registrar pins.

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
