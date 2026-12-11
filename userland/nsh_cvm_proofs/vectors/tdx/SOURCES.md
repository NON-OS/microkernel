# TDX test vectors

Every file here is public data. None is a secret.

| File | What it is | Source |
|---|---|---|
| `v4-td10.quote` | A TDX quote, version 4, TDX 1.0 TD report. | The `dcap-qvl` crate 0.7.1 on crates.io, `sample/tdx_quote`, its first 4936 bytes: the file ends in 70 zero bytes after the signature data, which a quote does not hold. |
| `v5-td15.quote` | A TDX quote, version 5, body type 3 (TDX 1.5 TD report). | The same crate, `sample/tdx_quote_outdated`. |
| `v5-body4.quote` | A TDX quote, version 5, body type 4, which the check does not read. | The same crate, `sample/tdx_quote_td15ex`. |

The pinned Intel SGX Root CA (`userland/nsh_cvm/roots/tdx/intel-sgx-root.der`)
is the certificate `certificates.trustedservices.intel.com` serves as
`Intel_SGX_Provisioning_Certification_RootCA.cer`, SHA-256 fingerprint
`44A0196B2B99F889B8E149E95B807A350E7424964399E885A7CBB8CCFAB674D3`. Each
quote carries it as the third certificate of its PCK chain, byte for byte.

Each quote was checked independently of `nsh_cvm` with OpenSSL: the PCK
chain to the pinned root, the QE report signature under the PCK key, the
QE report data as SHA-256 of the attestation key and the QE
authentication data, and the quote signature under the attestation key.
