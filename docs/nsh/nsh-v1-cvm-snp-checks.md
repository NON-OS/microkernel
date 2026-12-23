# nsh/1 and confidential VMs: SEV-SNP checks

This page covers the SEV-SNP checks the client runs in order, its SEV-SNP policy, what the check does not establish, and the state of the system.

### What the client checks, in order

The report fields are judged only after its signature has verified under
a key the pinned chain endorses ([`userland/nsh_cvm/src/snp/check.rs:31`](../../userland/nsh_cvm/src/snp/check.rs#L31 "check")). The refusal names are
[`userland/nsh_cvm/src/snp/refusal.rs:69`](../../userland/nsh_cvm/src/snp/refusal.rs#L69 "Format").

| # | Check | Refusal |
|---|---|---|
| 1 | The report is 1184 bytes, its version is 2, 3 or 5, and each signature half has its top 24 bytes zero ([`userland/nsh_cvm/src/snp/report.rs:84`](../../userland/nsh_cvm/src/snp/report.rs#L84 "parse")). | `snp-format` |
| 2 | `SIGNATURE_ALGO` is 1, ECDSA P-384 with SHA-384 ([`userland/nsh_cvm/src/snp/report.rs:28`](../../userland/nsh_cvm/src/snp/report.rs#L28 "ECDSA_P384_SHA384")). | `snp-algorithm` |
| 3 | The certificate parses: X.509 version 3, the same signature algorithm inside and outside the TBS, no unknown critical extension, no extension twice, nothing trailing; and the time of the check is within its `notBefore` and `notAfter` ([`userland/nsh_cvm/src/x509/parse.rs:28`](../../userland/nsh_cvm/src/x509/parse.rs#L28 "parse"), [`userland/nsh_cvm/src/x509/ext.rs:57`](../../userland/nsh_cvm/src/x509/ext.rs#L57 "twice"), [`userland/nsh_cvm/src/snp/check.rs:41`](../../userland/nsh_cvm/src/snp/check.rs#L41 "valid_at")). | `snp-cert` |
| 4 | The signing key field (bits 2 to 4 at `0x48`) names a VCEK (0) or a VLEK (1) ([`userland/nsh_cvm/src/snp/report.rs:98`](../../userland/nsh_cvm/src/snp/report.rs#L98 "signing_key"), [`userland/nsh_cvm/src/snp/check.rs:43`](../../userland/nsh_cvm/src/snp/check.rs#L43 "Vcek")). | `snp-key-kind` |
| 5 | The certificate is signed, RSASSA-PSS with SHA-384 and a 48-byte salt, by the pinned ASK (VCEK) or ASVK (VLEK) of a generation the policy accepts, and its issuer is the subject of that key. A certificate only the key of the other kind signed is refused as `snp-key-kind` ([`userland/nsh_cvm/src/snp/chain.rs:45`](../../userland/nsh_cvm/src/snp/chain.rs#L45 "endorse"), [`userland/nsh_cvm/src/x509/mod.rs:89`](../../userland/nsh_cvm/src/x509/mod.rs#L89 "signed_by"), [`userland/nsh_cvm/src/x509/mod.rs:40`](../../userland/nsh_cvm/src/x509/mod.rs#L40 "PSS_SHA384")). | `snp-chain`, `snp-key-kind` |
| 6 | At least one AMD revocation list the policy holds is signed, RSASSA-PSS with SHA-384, by the pinned ARK of that generation, names that ARK as issuer, and covers the time of the check (from `thisUpdate`, before `nextUpdate`). A list that fails any of these is not read ([`userland/nsh_cvm/src/snp/revoke.rs:51`](../../userland/nsh_cvm/src/snp/revoke.rs#L51 "not_revoked")). | `snp-revocation` |
| 7 | No such list names the serial of the pinned ASK or ASVK, or of the certificate ([`userland/nsh_cvm/src/snp/revoke.rs:42`](../../userland/nsh_cvm/src/snp/revoke.rs#L42 "revoked_under")). | `snp-revoked` |
| 8 | The certificate key is a P-384 point ([`userland/nsh_cvm/src/snp/check.rs:49`](../../userland/nsh_cvm/src/snp/check.rs#L49 "P384")). | `snp-key-type` |
| 9 | The report signature verifies under that key ([`userland/nsh_cvm/src/snp/check.rs:51`](../../userland/nsh_cvm/src/snp/check.rs#L51 "verify_p384")). | `snp-signature` |
| 10 | For a VCEK, its `hwID` extension is `CHIP_ID` in the report: all 64 bytes on Milan and Genoa; on Turin the first 8, the other 56 zero ([`userland/nsh_cvm/src/snp/fields.rs:73`](../../userland/nsh_cvm/src/snp/fields.rs#L73 "chip_matches")). | `snp-chip-id` |
| 11 | `REPORTED_TCB` sets no byte its generation reserves, and the certificate patch levels (boot loader, TEE, SNP, microcode, and on Turin alone FMC) are exactly its components ([`userland/nsh_cvm/src/snp/fields.rs:84`](../../userland/nsh_cvm/src/snp/fields.rs#L84 "tcb_matches")). | `snp-tcb-mismatch` |
| 12 | Each component is at least the policy minimum for that generation ([`userland/nsh_cvm/src/snp/fields.rs:43`](../../userland/nsh_cvm/src/snp/fields.rs#L43 "at_least")). | `snp-tcb-low` |
| 13 | The guest policy has bit 17 set, `DEBUG` (bit 19) clear and `MIGRATE_MA` (bit 18) clear ([`userland/nsh_cvm/src/snp/fields.rs:65`](../../userland/nsh_cvm/src/snp/fields.rs#L65 "guest_policy_ok")). | `snp-guest-policy` |
| 14 | `VMPL` is the one the policy names ([`userland/nsh_cvm/src/snp/fields.rs:49`](../../userland/nsh_cvm/src/snp/fields.rs#L49 "vmpl")). | `snp-vmpl` |
| 15 | `REPORT_DATA` is the one this handshake asks for, compared in constant time ([`userland/nsh_cvm/src/snp/fields.rs:52`](../../userland/nsh_cvm/src/snp/fields.rs#L52 "ct_eq")). | `snp-report-data` |
| 16 | `MEASUREMENT` is the launch digest of an accepted release ([`userland/nsh_cvm/src/snp/fields.rs:56`](../../userland/nsh_cvm/src/snp/fields.rs#L56 "Measurement")). | `snp-measurement` |
| 17 | `GUEST_SVN` is at least the policy minimum ([`userland/nsh_cvm/src/snp/fields.rs:57`](../../userland/nsh_cvm/src/snp/fields.rs#L57 "min_guest_svn")). | `snp-guest-svn` |

A passed check gives the generation, the kind of key, the TCB, the index
of the accepted release, `CHIP_ID`, and `HOST_DATA`. `HOST_DATA` is set by
the hypervisor and is reported, never trusted
([`userland/nsh_cvm/src/snp/policy.rs:57`](../../userland/nsh_cvm/src/snp/policy.rs#L57 "SnpVerdict")).

### The SEV-SNP policy of the client

The policy is [`userland/nsh_cvm/src/snp/policy.rs:24`](../../userland/nsh_cvm/src/snp/policy.rs#L24 "SnpPolicy").

| Item | Rule |
|---|---|
| generations | Each accepted generation with its lowest TCB. A generation not listed is never used to verify. |
| measurements | The launch digests of the accepted releases, 48 bytes each. |
| `vmpl` | The VMPL the report must name. |
| `min_guest_svn` | The lowest `GUEST_SVN` accepted. |
| `crls` | AMD revocation lists, DER, as `kdsintf.amd.com/vcek/v1/{product}/crl` and `/vlek/v1/{product}/crl` serve them. On 2026-12-09 the two lists of each generation were the same bytes
([`userland/nsh_cvm_proofs/vectors/snp/SOURCES.md:12`](../../userland/nsh_cvm_proofs/vectors/snp/SOURCES.md#L12 "crl")), issued 2026-11-24 ([`userland/nsh_cvm_proofs/src/tests/snp_revoke.rs:39`](../../userland/nsh_cvm_proofs/src/tests/snp_revoke.rs#L39 "milan_a")), next update 2027-01-09 01:00 UTC ([`userland/nsh_cvm_proofs/src/snp_vectors.rs:41`](../../userland/nsh_cvm_proofs/src/snp_vectors.rs#L41 "NEXT_UPDATE")), and revoked neither recorded VCEK ([`userland/nsh_cvm_proofs/src/tests/snp_revoke.rs:35`](../../userland/nsh_cvm_proofs/src/tests/snp_revoke.rs#L35 "the_amd_lists_admit_a_report_only_inside_their_time")). |
| `now` | The time of the check, seconds since 1970, from the clock of the client. |

### What the check does not establish

- **A trusted clock.** `now` is the clock of the client. A client whose
  clock is set back accepts a list past its `nextUpdate`; a list fetched
  later but withheld from the client leaves it on the older one. The lists
  reach the client with its policy; a signed bundle of them with a floor
  on their issue time is not built.
- **Validity of the pinned keys.** The VCEK or VLEK must cover the time
  of the check (step 3); the pinned ASK, ASVK and ARK are trusted by pin,
  and their own validity periods are not read
  ([`userland/nsh_cvm/src/snp/chain.rs:45`](../../userland/nsh_cvm/src/snp/chain.rs#L45 "endorse")).
- **The ID block.** `ID_KEY_DIGEST` and `AUTHOR_KEY_DIGEST` are not
  required. The release identity is its `MEASUREMENT`.
- **Side channels and firmware faults.** The check proves what the CPU
  firmware signed at the TCB it reports. A TCB below a fix for a known
  fault is refused only through the policy minimum.

### State of the system

- The check runs over a report and a certificate given to it
  ([`userland/nsh_cvm/src/snp/check.rs:31`](../../userland/nsh_cvm/src/snp/check.rs#L31 "check")). The
  `NONOSATT` version 6 document carries no SNP report
  ([`userland/nsh_attest/src/doc/parse.rs:43`](../../userland/nsh_attest/src/doc/parse.rs#L43 "body")), and the NØNOS
  kernel does not run as an SEV-SNP guest: it neither validates its pages
  nor speaks to the firmware through a GHCB. A report from a NØNOS guest
  needs both, and a machine with SEV-SNP to run them on.
- The check is proved on two reports recorded on EPYC Milan machines, one
  of them an Azure confidential VM, with the VCEKs the AMD Key Distribution
  Service issued for their chips
  ([`userland/nsh_cvm_proofs/vectors/snp/SOURCES.md:7`](../../userland/nsh_cvm_proofs/vectors/snp/SOURCES.md#L7 "milan")). No Genoa or Turin
  report is among the vectors; the Turin layout is proved on a genuine
  Turin VCEK ([`userland/nsh_cvm_proofs/vectors/snp/SOURCES.md:15`](../../userland/nsh_cvm_proofs/vectors/snp/SOURCES.md#L15 "turin")).
