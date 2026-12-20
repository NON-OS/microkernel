# nsh/1 and Intel TDX: evidence, binding and root

This page covers the TDX evidence a host sends, how it is bound to the session, and the root the client pins.

## The evidence

A TDX quote, version 4 or 5, as the Intel quoting enclave produces it
(Intel, "TDX DCAP Quoting Library API", appendix A.3 and A.4). All
integers are little-endian.

| Part | Size | Content |
|---|---|---|
| Header | 48 | Version 4 or 5, attestation key type 2 (ECDSA P-256), TEE type `0x81`, the Intel QE vendor id `939A7233F79C4CA9940A0DB3957F0607`. |
| Body | 584 (version 4); on version 5 a type and a size, then 584 (type 2) or 648 (type 3) | The TD report: TEE_TCB_SVN, MRSEAM, MRSIGNERSEAM, SEAM attributes, TD attributes, XFAM, MRTD, MRCONFIGID, MROWNER, MROWNERCONFIG, RTMR 0 to 3, REPORTDATA. |
| Signature data | the size before it, to the last byte | The quote signature, the attestation key, and certification data type 6: the QE report, its signature, the QE authentication data, and certification data type 5, the PCK chain in PEM. |

The quote is at most 16 KiB. Nothing may follow the signature data.

## The binding

The guest asks its TDX module for a TD report with:

```
REPORTDATA = SHA-512("nsh/1 tdx report\0" || challenge)
```

where `challenge` is the 32-byte attestation challenge of the handshake
([nsh-v1-attest.md](nsh-v1-attest.md), "The challenge").

Implemented in: `userland/nsh_cvm/src/tdx/bind.rs`.

## The pinned root

The client holds the Intel SGX Root CA, as
`certificates.trustedservices.intel.com` serves it
(`Intel_SGX_Provisioning_Certification_RootCA.cer`, SHA-256 fingerprint
`44A0196B2B99F889B8E149E95B807A350E7424964399E885A7CBB8CCFAB674D3`), in
`userland/nsh_cvm/roots/tdx/`. The PCK chain in the quote is the PCK
certificate, then the Intel SGX PCK Platform CA or Processor CA. A third
certificate, when present, must be the pinned root byte for byte.

The client also holds the identity of the Intel TDX quoting enclave:
MRSIGNER `DC9E2A7C6F948F17474E34A7FC43ED030F7C1563F1BABDDF6340C82E0E54A8C5`
and ISVPRODID 2.
