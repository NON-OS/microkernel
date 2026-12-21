# nsh/1 and confidential VMs: SEV-SNP evidence

This page covers the AMD SEV-SNP evidence a host sends, how it is bound to the session, and the keys the client pins.

## AMD SEV-SNP

### The evidence

| Item | Size | From |
|---|---|---|
| `ATTESTATION_REPORT` | 1184 bytes, versions 2, 3 and 5 ([`userland/nsh_cvm/src/snp/report.rs:23`](../../userland/nsh_cvm/src/snp/report.rs#L23 "REPORT_LEN"), [`userland/nsh_cvm/src/snp/report.rs:26`](../../userland/nsh_cvm/src/snp/report.rs#L26 "VERSIONS")) | The request `MSG_REPORT_REQ` the guest makes to its firmware (AMD 56860, 7.3). |
| Endorsement key certificate | DER, at most 8 KiB ([`userland/nsh_cvm/src/x509/parse.rs:25`](../../userland/nsh_cvm/src/x509/parse.rs#L25 "MAX_CERT")) | The VCEK for the chip and `REPORTED_TCB` of the report, or a VLEK of the provider. The host sends it; the client trusts it only once a pinned key has signed it ([`userland/nsh_cvm/src/snp/check.rs:47`](../../userland/nsh_cvm/src/snp/check.rs#L47 "endorse")). |

The report signature is ECDSA P-384 over SHA-384 of bytes `0x000` to
`0x29F` ([`userland/nsh_cvm/src/snp/report.rs:24`](../../userland/nsh_cvm/src/snp/report.rs#L24 "SIGNED_LEN"), [`userland/nsh_cvm/src/snp/check.rs:50`](../../userland/nsh_cvm/src/snp/check.rs#L50 "SIGNED_LEN")). `r` and `s` are 72 bytes each, little-endian, at `0x2A0` and
`0x2E8`; their top 24 bytes are zero ([`userland/nsh_cvm/src/snp/report.rs:71`](../../userland/nsh_cvm/src/snp/report.rs#L71 "half"), [`userland/nsh_cvm/src/snp/report.rs:104`](../../userland/nsh_cvm/src/snp/report.rs#L104 "half")).

### The binding

The guest asks for its report with:

```
REPORT_DATA = SHA-512("nsh/1 snp report\0" || challenge)
```

where `challenge` is the 32-byte attestation challenge of the handshake
([nsh-v1-attest.md](nsh-v1-attest.md), "The challenge"), which already
covers `TH(SERVER_HELLO)` and the host keys. A report made for another
session or another host key is refused ([`userland/nsh_cvm/src/snp/bind.rs:28`](../../userland/nsh_cvm/src/snp/bind.rs#L28 "report_data"),
[`userland/nsh_cvm/src/snp/bind.rs:25`](../../userland/nsh_cvm/src/snp/bind.rs#L25 "LABEL")).

### The pinned keys

For each EPYC generation (Milan, Genoa, Turin) the client holds the AMD
Root Key (ARK), the AMD SEV Key (ASK), which signs every VCEK, and the AMD
SEV VLEK Key (ASVK), which signs every VLEK. They are the certificates
`kdsintf.amd.com` serves at `/vcek/v1/{product}/cert_chain` and
`/vlek/v1/{product}/cert_chain` ([`userland/nsh_cvm/src/snp/product.rs:19`](../../userland/nsh_cvm/src/snp/product.rs#L19 "kdsintf")), kept as DER in
`userland/nsh_cvm/roots/snp/` ([`userland/nsh_cvm/src/snp/product.rs:64`](../../userland/nsh_cvm/src/snp/product.rs#L64 "ask")). The proofs show each ARK signs itself, its
ASK and its ASVK, and signs the keys of no other generation
([`userland/nsh_cvm_proofs/src/tests/snp_roots.rs:28`](../../userland/nsh_cvm_proofs/src/tests/snp_roots.rs#L28 "each_ark_signs_itself_its_ask_and_its_asvk"),
[`userland/nsh_cvm_proofs/src/tests/snp_roots.rs:45`](../../userland/nsh_cvm_proofs/src/tests/snp_roots.rs#L45 "no_ark_signs_another_generations_keys")).

The client checks the endorsement key certificate against the pinned ASK
or ASVK directly. It does not read a chain the host sends
([`userland/nsh_cvm/src/snp/chain.rs:45`](../../userland/nsh_cvm/src/snp/chain.rs#L45 "endorse"), [`userland/nsh_cvm/src/snp/chain.rs:28`](../../userland/nsh_cvm/src/snp/chain.rs#L28 "issuer")).
