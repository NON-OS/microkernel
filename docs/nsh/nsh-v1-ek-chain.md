# nsh/1 enrolment: the EK public area and chain

This page covers the EK public area, the certificate chain behind it, and the roots the registrar pins.

## The EK public area

The registrar takes the EK as the TPM2B_PUBLIC the TPM returns, and
accepts exactly the TCG EK Credential Profile 2.0 template L-1 (RSA 2048)
or L-2 (ECC NIST P-256): type, name algorithm SHA-256, object attributes
`0x000300B2`, PolicyA, AES-128-CFB, a null scheme, 2048 bits with the
default exponent or the P-256 curve with a null KDF, then the key
([`userland/nsh_ek/src/public.rs:47`](../../userland/nsh_ek/src/public.rs#L47 "shape"), attributes [`userland/nsh_ek/src/public.rs:31`](../../userland/nsh_ek/src/public.rs#L31 "EK_ATTRIBUTES"), [`userland/nsh_ek/src/public.rs:33`](../../userland/nsh_ek/src/public.rs#L33 "POLICY_A")). Any
other object is refused, so the credential is made only to a key the TPM
derived from its endorsement seed under that template
([`userland/nsh_ek/src/public.rs:76`](../../userland/nsh_ek/src/public.rs#L76 "parse")).

## The EK chain

| Check | Refusal |
|---|---|
| The EK certificate and every intermediate parse (X.509 version 3, one signature algorithm inside and outside, no unknown critical extension; [`userland/nsh_cvm/src/x509/parse.rs:45`](../../userland/nsh_cvm/src/x509/parse.rs#L45 "version"), [`userland/nsh_cvm/src/x509/parse.rs:49`](../../userland/nsh_cvm/src/x509/parse.rs#L49 "alg"), [`userland/nsh_cvm/src/x509/ext.rs:76`](../../userland/nsh_cvm/src/x509/ext.rs#L76 "KNOWN_CRITICAL")). | `Cert` |
| The key the certificate carries is the EK: the same modulus with exponent 65537, or the same P-256 point ([`userland/nsh_ek/src/chain.rs:57`](../../userland/nsh_ek/src/chain.rs#L57 "same_key")). | `Key` |
| The certificate is signed by a pinned root, or by an intermediate that is, through at most two intermediates ([`userland/nsh_ek/src/chain.rs:43`](../../userland/nsh_ek/src/chain.rs#L43 "MAX_DEPTH"), [`userland/nsh_ek/src/chain.rs:67`](../../userland/nsh_ek/src/chain.rs#L67 "leads")). | `Chain` |

The refusals are [`userland/nsh_ek/src/chain.rs:46`](../../userland/nsh_ek/src/chain.rs#L46 "EkRefusal") and the check is
[`userland/nsh_ek/src/chain.rs:79`](../../userland/nsh_ek/src/chain.rs#L79 "check_ek").

- Signatures read: RSASSA-PKCS1-v1_5 with SHA-256, RSASSA-PSS with
  SHA-384, and ECDSA with SHA-256 or SHA-384 over P-256 or P-384
  ([`userland/nsh_cvm/src/x509/key.rs:76`](../../userland/nsh_cvm/src/x509/key.rs#L76 "is_pss_sha384"), [`userland/nsh_cvm/src/x509/key.rs:93`](../../userland/nsh_cvm/src/x509/key.rs#L93 "ECDSA_SHA256")).
- An EK certificate has an empty subject and names the TPM in a critical
  subjectAltName, which the reader accepts ([`userland/nsh_cvm/src/x509/ext.rs:30`](../../userland/nsh_cvm/src/x509/ext.rs#L30 "subjectAltName")).
- The intermediates come with the request, read from the AIA URL in the
  EK certificate. They are trusted only once a pinned root has signed them
  ([`userland/nsh_ek/src/chain.rs:20`](../../userland/nsh_ek/src/chain.rs#L20 "AIA")).
- Validity periods are not read: the `notBefore` and `notAfter` of the
  EK certificate, an intermediate or a root are not compared with any
  clock ([`userland/nsh_ek/src/chain.rs:79`](../../userland/nsh_ek/src/chain.rs#L79 "check_ek")).
  An EK certificate is issued for the life of its TPM, and vendors leave
  TPMs in service past the dates they wrote into it.

### The pinned roots

The roots are [`userland/nsh_ek/src/chain.rs:36`](../../userland/nsh_ek/src/chain.rs#L36 "ROOTS").

| Root | Served at |
|---|---|
| Infineon OPTIGA(TM) RSA Root CA | `pki.infineon.com/OptigaRsaRootCA/OptigaRsaRootCA.crt` |
| Infineon OPTIGA(TM) ECC Root CA | `pki.infineon.com/OptigaEccRootCA/OptigaEccRootCA.crt` |
| AMD fTPM (AMDTPM) | `ftpm.amd.com/pki/aia/264D39A23CEB5D5B49D610044EEBD121` |

Their sources and fingerprints are in
[`userland/nsh_ek_proofs/vectors/SOURCES.md:18`](../../userland/nsh_ek_proofs/vectors/SOURCES.md#L18 "infineon").
A TPM from any other vendor is refused at `Chain`: STMicroelectronics,
Nuvoton and Intel PTT are not pinned.
