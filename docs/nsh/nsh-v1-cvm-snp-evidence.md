# nsh/1 and confidential VMs: SEV-SNP evidence

This page covers the AMD SEV-SNP evidence a host sends, how it is bound to the session, and the keys the client pins.

## AMD SEV-SNP

### The evidence

| Item | Size | From |
|---|---|---|
| `ATTESTATION_REPORT` | 1184 bytes, versions 2, 3 and 5 | The request `MSG_REPORT_REQ` the guest makes to its firmware (AMD 56860, 7.3). |
| Endorsement key certificate | DER, at most 8 KiB | The VCEK for the chip and `REPORTED_TCB` of the report, or a VLEK of the provider. The host sends it; the client trusts it only once a pinned key has signed it. |

The report signature is ECDSA P-384 over SHA-384 of bytes `0x000` to
`0x29F`. `r` and `s` are 72 bytes each, little-endian, at `0x2A0` and
`0x2E8`; their top 24 bytes are zero.

### The binding

The guest asks for its report with:

```
REPORT_DATA = SHA-512("nsh/1 snp report\0" || challenge)
```

where `challenge` is the 32-byte attestation challenge of the handshake
([nsh-v1-attest.md](nsh-v1-attest.md), "The challenge"), which already
covers `TH(SERVER_HELLO)` and the host keys. A report made for another
session or another host key is refused.

Implemented in: `userland/nsh_cvm/src/snp/bind.rs`.

### The pinned keys

For each EPYC generation (Milan, Genoa, Turin) the client holds the AMD
Root Key (ARK), the AMD SEV Key (ASK), which signs every VCEK, and the AMD
SEV VLEK Key (ASVK), which signs every VLEK. They are the certificates
`kdsintf.amd.com` serves at `/vcek/v1/{product}/cert_chain` and
`/vlek/v1/{product}/cert_chain`, kept as DER in
`userland/nsh_cvm/roots/snp/`. The proofs show each ARK signs itself, its
ASK and its ASVK, and signs the keys of no other generation.

The client checks the endorsement key certificate against the pinned ASK
or ASVK directly. It does not read a chain the host sends.
