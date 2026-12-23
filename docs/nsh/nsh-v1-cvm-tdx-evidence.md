# nsh/1 and Intel TDX: evidence, binding and root

This page covers the TDX evidence a host sends, how it is bound to the session, and the root the client pins.

## The evidence

A TDX quote, version 4 or 5, as the Intel quoting enclave produces it
(Intel, "TDX DCAP Quoting Library API", appendix A.3 and A.4). All
integers are little-endian ([`userland/nsh_cvm/src/tdx/quote.rs:64`](../../userland/nsh_cvm/src/tdx/quote.rs#L64 "parse")).

| Part | Size | Content |
|---|---|---|
| Header | 48 | Version 4 or 5, attestation key type 2 (ECDSA P-256), TEE type `0x81`, the Intel QE vendor id `939A7233F79C4CA9940A0DB3957F0607` ([`userland/nsh_cvm/src/tdx/quote.rs:22`](../../userland/nsh_cvm/src/tdx/quote.rs#L22 "TEE_TDX"), [`userland/nsh_cvm/src/tdx/quote.rs:25`](../../userland/nsh_cvm/src/tdx/quote.rs#L25 "INTEL_QE_VENDOR")). |
| Body | 584 (version 4); on version 5 a type and a size, then 584 (type 2) or 648 (type 3) ([`userland/nsh_cvm/src/tdx/quote.rs:87`](../../userland/nsh_cvm/src/tdx/quote.rs#L87 "TD10_LEN")) | The TD report: TEE_TCB_SVN, MRSEAM, MRSIGNERSEAM, SEAM attributes, TD attributes, XFAM, MRTD, MRCONFIGID, MROWNER, MROWNERCONFIG, RTMR 0 to 3, REPORTDATA ([`userland/nsh_cvm/src/tdx/fields.rs:88`](../../userland/nsh_cvm/src/tdx/fields.rs#L88 "report_data")). |
| Signature data | the size before it, to the last byte | The quote signature, the attestation key, and certification data type 6: the QE report, its signature, the QE authentication data, and certification data type 5, the PCK chain in PEM ([`userland/nsh_cvm/src/tdx/sigdata.rs:26`](../../userland/nsh_cvm/src/tdx/sigdata.rs#L26 "CERT_QE_REPORT")). |

The quote is at most 16 KiB ([`userland/nsh_cvm/src/tdx/quote.rs:32`](../../userland/nsh_cvm/src/tdx/quote.rs#L32 "MAX_QUOTE")). Nothing may follow the signature data
([`userland/nsh_cvm/src/tdx/quote.rs:96`](../../userland/nsh_cvm/src/tdx/quote.rs#L96 "sig_len")).

## The binding

The guest asks its TDX module for a TD report with:

```
REPORTDATA = SHA-512("nsh/1 tdx report\0" || challenge)
```

where `challenge` is the 32-byte attestation challenge of the handshake
([nsh-v1-attest.md](nsh-v1-attest.md), "The challenge";
[`userland/nsh_cvm/src/tdx/bind.rs:28`](../../userland/nsh_cvm/src/tdx/bind.rs#L28 "report_data"), [`userland/nsh_cvm/src/tdx/bind.rs:25`](../../userland/nsh_cvm/src/tdx/bind.rs#L25 "LABEL")).

## The pinned root

The client holds the Intel SGX Root CA, as
`certificates.trustedservices.intel.com` serves it
(`Intel_SGX_Provisioning_Certification_RootCA.cer`, SHA-256 fingerprint
`44A0196B2B99F889B8E149E95B807A350E7424964399E885A7CBB8CCFAB674D3`,
[`userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md:19`](../../userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md#L19 "44A0196B")), in
`userland/nsh_cvm/roots/tdx/` ([`userland/nsh_cvm/src/tdx/pck.rs:30`](../../userland/nsh_cvm/src/tdx/pck.rs#L30 "ROOT")). The PCK chain in the quote is the PCK
certificate, then the Intel SGX PCK Platform CA or Processor CA
([`userland/nsh_cvm/src/tdx/pck.rs:31`](../../userland/nsh_cvm/src/tdx/pck.rs#L31 "INTERMEDIATES")). A third
certificate, when present, must be the pinned root byte for byte
([`userland/nsh_cvm/src/tdx/pck.rs:53`](../../userland/nsh_cvm/src/tdx/pck.rs#L53 "ROOT")).

The client also holds the identity of the Intel TDX quoting enclave:
MRSIGNER `DC9E2A7C6F948F17474E34A7FC43ED030F7C1563F1BABDDF6340C82E0E54A8C5`
and ISVPRODID 2 ([`userland/nsh_cvm/src/tdx/check.rs:34`](../../userland/nsh_cvm/src/tdx/check.rs#L34 "INTEL_QE_MRSIGNER"),
[`userland/nsh_cvm/src/tdx/check.rs:38`](../../userland/nsh_cvm/src/tdx/check.rs#L38 "TDX_QE_PROD_ID")).
