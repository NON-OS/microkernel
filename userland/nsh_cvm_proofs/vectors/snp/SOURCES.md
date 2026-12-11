# SEV-SNP test vectors

Every file here is public data. None is a secret.

| File | What it is | Source |
|---|---|---|
| `milan-a.report` | An ATTESTATION_REPORT, version 2, from an EPYC Milan guest at VMPL 0. | The `sev` crate 9.0.0 on crates.io, `tests/certs_data/report_milan.hex`, decoded from hex. |
| `milan-a.vcek.der` | The VCEK that signed it. | The same crate, `tests/certs_data/vcek_milan.der`. |
| `milan-b.report` | An ATTESTATION_REPORT, version 2, from an Azure EPYC Milan confidential VM. | The `az-snp-vtpm` crate 0.8.2 on crates.io, `test/hcl-report-snp.bin`, bytes 32 to 1216 (the HCL report header is 32 bytes). |
| `milan-b.vcek.der` | The VCEK that signed it. | The AMD Key Distribution Service, `kdsintf.amd.com/vcek/v1/Milan/{chip id}` with `blSPL=03`, `teeSPL=00`, `snpSPL=08`, `ucodeSPL=115`, the chip id and REPORTED_TCB of the report. |
| `milan-other-chip.vcek.der` | A genuine Milan VCEK for another chip than that of either report. | The `az-snp-vtpm` crate 0.8.2, `test/certs.pem`, its first certificate. |
| `turin.vcek.der` | A genuine Turin VCEK, with its 8-byte hwID and FMC patch level. | The `sev` crate 9.0.0, `tests/certs_data/vcek_turin.der`. |

The pinned ARK, ASK and ASVK of each generation (`userland/nsh_cvm/roots/snp`)
are the certificates `kdsintf.amd.com/vcek/v1/{product}/cert_chain` and
`kdsintf.amd.com/vlek/v1/{product}/cert_chain` serve, for Milan, Genoa and
Turin. They are byte for byte the certificates the `sev` crate 9.0.0 builds
in. `src/tests/snp_roots.rs` proves each ASK and ASVK is signed by the ARK of its generation.

Each report was checked independently of `nsh_cvm` with OpenSSL: its
signature over bytes 0 to 0x2A0 under its VCEK key, and its VCEK chain
to the pinned ARK through the pinned ASK.
