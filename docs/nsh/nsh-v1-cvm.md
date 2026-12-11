# nsh/1 and confidential VMs

On a machine someone else runs, the hosting provider controls the
hypervisor, the memory of every ordinary guest, and any virtual TPM it
offers. A TPM quote from such a guest proves what the virtual TPM of the provider
was told, which the provider decides. A confidential VM moves the root
of trust from the provider to the CPU vendor: the CPU measures the guest at
launch, encrypts its memory, and signs a report with a key only the CPU
holds, under a chain that ends at the vendor root.

`nsh_cvm` is the client check of that report. It runs offline, from
roots pinned in the client, so a provider that answers for the vendor key
server gains nothing. The SEV-SNP check is below; the TDX check is in
[nsh-v1-cvm-tdx.md](nsh-v1-cvm-tdx.md). What each hosting mode protects
against the provider is in [nsh-v1-trust-modes.md](nsh-v1-trust-modes.md).

Implemented in: `userland/nsh_cvm`. Proofs: `userland/nsh_cvm_proofs`.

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

### What the client checks, in order

The report fields are judged only after its signature has verified under
a key the pinned chain endorses.

| # | Check | Refusal |
|---|---|---|
| 1 | The report is 1184 bytes, its version is 2, 3 or 5, and each signature half has its top 24 bytes zero. | `snp-format` |
| 2 | `SIGNATURE_ALGO` is 1, ECDSA P-384 with SHA-384. | `snp-algorithm` |
| 3 | The certificate parses: X.509 version 3, the same signature algorithm inside and outside the TBS, no unknown critical extension, no extension twice, nothing trailing. | `snp-cert` |
| 4 | The signing key field (bits 2 to 4 at `0x48`) names a VCEK (0) or a VLEK (1). | `snp-key-kind` |
| 5 | The certificate is signed, RSASSA-PSS with SHA-384 and a 48-byte salt, by the pinned ASK (VCEK) or ASVK (VLEK) of a generation the policy accepts, and its issuer is the subject of that key. A certificate only the key of the other kind signed is refused as `snp-key-kind`. | `snp-chain`, `snp-key-kind` |
| 6 | At least one AMD revocation list the policy holds is signed, RSASSA-PSS with SHA-384, by the pinned ARK of that generation, names that ARK as issuer, and covers the time of the check (from `thisUpdate`, before `nextUpdate`). A list that fails any of these is not read. | `snp-revocation` |
| 7 | No such list names the serial of the pinned ASK or ASVK, or of the certificate. | `snp-revoked` |
| 8 | The certificate key is a P-384 point. | `snp-key-type` |
| 9 | The report signature verifies under that key. | `snp-signature` |
| 10 | For a VCEK, its `hwID` extension is `CHIP_ID` in the report: all 64 bytes on Milan and Genoa; on Turin the first 8, the other 56 zero. | `snp-chip-id` |
| 11 | `REPORTED_TCB` sets no byte its generation reserves, and the certificate patch levels (boot loader, TEE, SNP, microcode, and on Turin alone FMC) are exactly its components. | `snp-tcb-mismatch` |
| 12 | Each component is at least the policy minimum for that generation. | `snp-tcb-low` |
| 13 | The guest policy has bit 17 set, `DEBUG` (bit 19) clear and `MIGRATE_MA` (bit 18) clear. | `snp-guest-policy` |
| 14 | `VMPL` is the one the policy names. | `snp-vmpl` |
| 15 | `REPORT_DATA` is the one this handshake asks for, compared in constant time. | `snp-report-data` |
| 16 | `MEASUREMENT` is the launch digest of an accepted release. | `snp-measurement` |
| 17 | `GUEST_SVN` is at least the policy minimum. | `snp-guest-svn` |

A passed check gives the generation, the kind of key, the TCB, the index
of the accepted release, `CHIP_ID`, and `HOST_DATA`. `HOST_DATA` is set by
the hypervisor and is reported, never trusted.

Implemented in: `userland/nsh_cvm/src/snp/check.rs`,
`userland/nsh_cvm/src/snp/fields.rs`, `userland/nsh_cvm/src/snp/chain.rs`,
`userland/nsh_cvm/src/snp/revoke.rs`, `userland/nsh_cvm/src/x509/`.

### The SEV-SNP policy of the client

| Item | Rule |
|---|---|
| generations | Each accepted generation with its lowest TCB. A generation not listed is never used to verify. |
| measurements | The launch digests of the accepted releases, 48 bytes each. |
| `vmpl` | The VMPL the report must name. |
| `min_guest_svn` | The lowest `GUEST_SVN` accepted. |
| `crls` | AMD revocation lists, DER, as `kdsintf.amd.com/vcek/v1/{product}/crl` and `/vlek/v1/{product}/crl` serve them. On 2026-12-09 the two lists of each generation were the same bytes, issued 2026-11-24, next update 2027-01-09 01:00 UTC, and revoked nothing. |
| `now` | The time of the check, seconds since 1970, from the clock of the client. |

### What the check does not establish

- **A trusted clock.** `now` is the clock of the client. A client whose
  clock is set back accepts a list past its `nextUpdate`; a list fetched
  later but withheld from the client leaves it on the older one. The lists
  reach the client with its policy; a signed bundle of them with a floor
  on their issue time is not built.
- **Certificate validity periods.** The check reads no certificate
  `notAfter`. A VCEK is bound to its chip and TCB, which steps 10 to 12
  check.
- **The ID block.** `ID_KEY_DIGEST` and `AUTHOR_KEY_DIGEST` are not
  required. The release identity is its `MEASUREMENT`.
- **Side channels and firmware faults.** The check proves what the CPU
  firmware signed at the TCB it reports. A TCB below a fix for a known
  fault is refused only through the policy minimum.

### State of the system

- The check runs over a report and a certificate given to it. The
  `NONOSATT` version 6 document carries no SNP report, and the NØNOS
  kernel does not run as an SEV-SNP guest: it neither validates its pages
  nor speaks to the firmware through a GHCB. A report from a NØNOS guest
  needs both, and a machine with SEV-SNP to run them on.
- The check is proved on two reports recorded on EPYC Milan machines, one
  of them an Azure confidential VM, with the VCEKs the AMD Key Distribution
  Service issued for their chips
  (`userland/nsh_cvm_proofs/vectors/snp/SOURCES.md`). No Genoa or Turin
  report is among the vectors; the Turin layout is proved on a genuine
  Turin VCEK.
