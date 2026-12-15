# SEV-SNP test vectors

Every file here is public data. None is a secret.

| File | What it is | Source |
|---|---|---|
| `milan-a.report` | An ATTESTATION_REPORT, version 2, from an EPYC Milan guest at VMPL 0. | The `sev` crate 9.0.0 on crates.io, `tests/certs_data/report_milan.hex`, decoded from hex. |
| `milan-a.vcek.der` | The VCEK that signed it. | The same crate, `tests/certs_data/vcek_milan.der`. |
| `milan-b.report` | An ATTESTATION_REPORT, version 2, from an Azure EPYC Milan confidential VM. | The `az-snp-vtpm` crate 0.8.2 on crates.io, `test/hcl-report-snp.bin`, bytes 32 to 1216 (the HCL report header is 32 bytes). |
| `milan-b.vcek.der` | The VCEK that signed it. | The AMD Key Distribution Service, `kdsintf.amd.com/vcek/v1/Milan/{chip id}` with `blSPL=03`, `teeSPL=00`, `snpSPL=08`, `ucodeSPL=115`, the chip id and REPORTED_TCB of the report. |
| `milan-other-chip.vcek.der` | A genuine Milan VCEK for another chip than that of either report. | The `az-snp-vtpm` crate 0.8.2, `test/certs.pem`, its first certificate. |
| `crl/milan.crl`, `crl/genoa.crl`, `crl/turin.crl` | The AMD revocation list of each generation, signed by its ARK. | `kdsintf.amd.com/vcek/v1/{Milan,Genoa,Turin}/crl`, fetched 2026-12-09. `/vlek/v1/{product}/crl` served the same bytes. Each verifies under the pinned ARK with `openssl crl -CAfile`. |
| `crl/test/ark.der`, `ask.der`, `vcek.der` | A test root, intermediate (serial `0x0a5c`) and P-384 key (serial `0x7ce4`), RSASSA-PSS with SHA-384 and a 48-byte salt, as AMD signs. | Made with OpenSSL 3 `req -x509` and `x509 -req` with `-sigopt rsa_padding_mode:pss -sigopt rsa_pss_saltlen:48 -sigopt rsa_mgf1_md:sha384`; the private keys were discarded. |
| `crl/test/revokes-none.crl`, `revokes-ask.crl`, `revokes-vcek.crl` | Lists the test root signed, from 2026-12-01 to 2027-01-01, revoking nothing, the test intermediate, or the test key. | OpenSSL 3 `ca -gencrl` with the same signature options and `-crl_lastupdate 20261201000000Z -crl_nextupdate 20270101000000Z`. |
| `turin.vcek.der` | A genuine Turin VCEK, with its 8-byte hwID and FMC patch level. | The `sev` crate 9.0.0, `tests/certs_data/vcek_turin.der`. |

The pinned ARK, ASK and ASVK of each generation (`userland/nsh_cvm/roots/snp`)
are the certificates `kdsintf.amd.com/vcek/v1/{product}/cert_chain` and
`kdsintf.amd.com/vlek/v1/{product}/cert_chain` serve, for Milan, Genoa and
Turin. They are byte for byte the certificates the `sev` crate 9.0.0 builds
in. `userland/nsh_cvm_proofs/src/tests/snp_roots.rs` proves each ASK and ASVK is signed by the ARK of its generation.

Each report was checked independently of `nsh_cvm` with OpenSSL: its
signature over bytes 0 to 0x2A0 under its VCEK key, and its VCEK chain
to the pinned ARK through the pinned ASK.
