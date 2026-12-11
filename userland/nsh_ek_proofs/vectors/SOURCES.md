# EK test vectors

Every file here is public data. None is a secret.

| File | What it is | Source |
|---|---|---|
| `infineon-rsa-mfr-035.der` | Infineon OPTIGA RSA Manufacturing CA 035, a genuine intermediate that signs EK certificates. | `pki.infineon.com/OptigaRsaMfrCA035/OptigaRsaMfrCA035.crt` |
| `infineon-ecc-mfr-035.der` | Infineon OPTIGA ECC Manufacturing CA 035. | `pki.infineon.com/OptigaEccMfrCA035/OptigaEccMfrCA035.crt` |
| `swtpm-ek-rsa.der` | An EK certificate for an RSA 2048 EK, from a software TPM provisioned by `swtpm_setup --create-ek-cert`. | Made for these proofs with swtpm 0.7.3 and `swtpm_localca`. |
| `swtpm-ek-rsa.public` | The TPM2B_PUBLIC of that EK, as `tpm2_createek -G rsa -u` wrote it. | The same software TPM. |
| `swtpm-localca.der` | The local CA that signed that EK certificate, used in the proofs as a root no vendor list holds. | The same `swtpm_localca` run. |

The pinned roots (`userland/nsh_ek/roots/`) are the certificates the
vendors serve:

| File | Root | Source | SHA-256 fingerprint |
|---|---|---|---|
| `infineon-rsa.der` | Infineon OPTIGA(TM) RSA Root CA | `pki.infineon.com/OptigaRsaRootCA/OptigaRsaRootCA.crt` | `899E35474C9807EB4C7F2F7A12DA0028FB250CD02154D0009FCA7D9C66574F3B` |
| `infineon-ecc.der` | Infineon OPTIGA(TM) ECC Root CA | `pki.infineon.com/OptigaEccRootCA/OptigaEccRootCA.crt` | `CFEB02FECD55AD7A73C6E1D11985D4C47DEE248AB63DCB66091A2489660443C3` |
| `amd-ftpm.der` | AMDTPM, the AMD firmware TPM root | `ftpm.amd.com/pki/aia/264D39A23CEB5D5B49D610044EEBD121` | `67BD2472A546751CACA5F358A78F80727531671338960A9BCFDFBE6A34D0C6A1` |

Each root and each manufacturing CA was checked with OpenSSL: each root
signs itself, and each manufacturing CA verifies under its root.
