# nsh/1 and Intel TDX

How the client checks the quote of an Intel TDX trust domain. The reasons
for checking hardware evidence at all, and the SEV-SNP check, are in
[nsh-v1-cvm.md](nsh-v1-cvm.md).

Implemented in: `userland/nsh_cvm/src/tdx/`. Proofs:
`userland/nsh_cvm_proofs` (`tdx_accept`, `tdx_refuse`, `tdx_fields`, `tdx_revoke`,
`tdx_tcb_info`, `tdx_tcb_grade`, `tdx_qe_identity`, `json_reader`).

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

## What the client checks, in order

The TD report is judged only after the quote signature has verified under
an attestation key a genuine quoting enclave vouched for.

| # | Check | Refusal |
|---|---|---|
| 1 | The quote is 48 bytes to 16 KiB, its parts fit, and nothing trails. | `tdx-format` |
| 2 | The version is 4 or 5. | `tdx-version` |
| 3 | The attestation key type is ECDSA P-256. | `tdx-key-type` |
| 4 | The TEE type is TDX. | `tdx-tee` |
| 5 | The QE vendor id is the one Intel uses. | `tdx-qe-vendor` |
| 6 | A version 5 body is type 2 or 3 at its size. | `tdx-body` |
| 7 | The certification data is type 6 holding type 5, each size exact. | `tdx-cert-data` |
| 8 | The PCK chain parses as strict PEM, the intermediate is signed by the pinned root and the PCK certificate by the intermediate (ECDSA P-256 with SHA-256), each named as Intel names them, and the PCK certificate carries the SGX extension with all of TCB components 1 to 16, the PCE SVN and the FMSPC. | `tdx-pck-chain` |
| 9 | The Intel SGX Root CA list and the list of the PCK CA that issued the PCK certificate are each held by the policy, signed by that issuer (ECDSA P-256 with SHA-256), named as its issuer, and cover the time of the check. A list failing any of these is not read. | `tdx-revocation` |
| 10 | The root list does not name the PCK CA, and the PCK CA list does not name the PCK certificate. | `tdx-revoked` |
| 11 | The QE report is signed by the PCK key. | `tdx-qe-signature` |
| 12 | The QE report data is SHA-256 of the attestation key and the QE authentication data, then 32 zero bytes. | `tdx-qe-binding` |
| 13 | The QE is the Intel TDX quoting enclave (MRSIGNER and ISVPRODID above), not in debug mode, at the lowest ISVSVN of the policy or above. | `tdx-qe-identity` |
| 13a | The QE Identity of the policy is signed like the TCB Info (step 17) under the same chain, is `TD_QE` version 2, and is current at the time of the check at the lowest evaluation number of the policy or above. | `tdx-qe-collateral` |
| 13b | The QE matches the QE Identity (MRSIGNER, ISVPRODID, MISCSELECT and ATTRIBUTES under their masks), and the first QE Identity level whose ISVSVN it meets has a grade the policy admits. That grade joins the TCB grade of the verdict. | `tdx-qe-identity` |
| 14 | The quote signature verifies under the attestation key, over the header and the body. | `tdx-signature` |
| 15 | TEE_TCB_SVN, and the TCB components and PCE SVN of the PCK, are each at least the policy minimum. | `tdx-tcb-low` |
| 16 | MRSIGNERSEAM and the SEAM attributes are zero: the TDX module is the one Intel signs. | `tdx-seam` |
| 17 | The TCB Info of the policy is signed (ECDSA P-256 with SHA-256, over the exact bytes of its `tcbInfo` value) by the Intel SGX TCB Signing certificate, which the pinned root signed; it is TCB Info version 3 for TDX, for the FMSPC of the PCK, issued at or before the time of the check and before its `nextUpdate`, at the lowest evaluation number of the policy or above. It is read as strict JSON: no escapes, fractions, duplicate names or trailing bytes, 64 KiB and 12 levels deep at most. | `tdx-tcb-info` |
| 18 | The TCB grade is accepted. The platform level is the first, in the order Intel lists them, whose SGX components and PCE SVN the PCK meets and whose TDX components TEE_TCB_SVN meets, from the third when the module major version (TEE_TCB_SVN byte 1) is not 0. For such a module, the `TDX_<major>` identity must match MRSIGNERSEAM and the masked SEAM attributes, and its level is the first whose ISVSVN TEE_TCB_SVN byte 0 meets. The grade is the worse of the two: `UpToDate`, `OutOfDate`, or, for any other status or no level met, unaccepted, which no policy admits. | `tdx-tcb-status` |
| 18a | No advisory the platform and module levels name (`advisoryIDs`, `INTEL-SA-<number>`) is one the policy refuses. | `tdx-tcb-advisory` |
| 19 | The DEBUG bit of the TD attributes is clear. | `tdx-debug` |
| 20 | REPORTDATA is the one this handshake asks for, compared in constant time. | `tdx-report-data` |
| 21 | MRTD and RTMR 0, 1 and 2 are together an accepted release. | `tdx-measurement` |
| 22 | MRCONFIGID, MROWNER and MROWNERCONFIG are the ones the policy names. | `tdx-config` |

A passed check gives the quote version, TEE_TCB_SVN, the FMSPC of the
platform, the TCB grade, the Intel advisories its levels name, the index of the accepted release, and RTMR 3, which the running
system extends and the check reports without comparing.

Implemented in: `userland/nsh_cvm/src/tdx/check.rs`,
`userland/nsh_cvm/src/tdx/fields.rs`, `userland/nsh_cvm/src/tdx/pck.rs`,
`userland/nsh_cvm/src/tdx/quote.rs`, `userland/nsh_cvm/src/tdx/sigdata.rs`,
`userland/nsh_cvm/src/tdx/pem.rs`, `userland/nsh_cvm/src/tdx/tcb/`,
`userland/nsh_cvm/src/json/`.

## The TDX policy of the client

| Item | Rule |
|---|---|
| releases | Each accepted release as MRTD with RTMR 0, 1 and 2. |
| config | MRCONFIGID, MROWNER and MROWNERCONFIG, as the launch must set them. |
| `min_tee_tcb_svn` | The lowest TEE_TCB_SVN, byte by byte. |
| `min_sgx_tcb` | The lowest PCK TCB components and PCE SVN. |
| `min_qe_svn` | The lowest ISVSVN of the quoting enclave. |
| `crls` | Intel revocation lists, DER: the SGX Root CA list (`certificates.trustedservices.intel.com/IntelSGXRootCA.der`) and the PCK Platform and Processor CA lists (`api.trustedservices.intel.com/sgx/certification/v4/pckcrl?ca=platform` and `ca=processor`, `encoding=der`). On 2026-12-09 the root list revoked nothing and ran to 2027-02-26; the Platform CA list revoked 57 PCK certificates and the Processor CA list 13, each running 30 days. |
| `now` | The time of the check, seconds since 1970, from the clock of the client. |
| `tcb_info`, `tcb_chain` | The TCB Info for the FMSPC of the platform, as `api.trustedservices.intel.com/tdx/certification/v4/tcb?fmspc=` serves it, and the PEM chain from its `TCB-Info-Issuer-Chain` header. On 2026-12-10 each file ran 30 days at evaluation 20. |
| `qe_identity` | The QE Identity, as `api.trustedservices.intel.com/tdx/certification/v4/qe/identity` serves it; its `SGX-Enclave-Identity-Issuer-Chain` header carries the same chain. On 2026-12-10 it ran 30 days at evaluation 20 with one level, ISVSVN 4, `UpToDate`. |
| `min_tcb_evaluation` | The lowest `tcbEvaluationDataNumber` the TCB Info and the QE Identity may carry, so a client never takes an older file. |
| `refused_advisories` | Intel advisory numbers the client refuses a platform or module to be open to, whatever the grade. |
| `worst_tcb` | `UpToDate` or `OutOfDate`: the worst grade admitted, for the platform, the module and the QE alike. |

## What the check does not establish

- **Advisories of the QE.** The QE Identity levels may name advisories;
  the check reports those of the platform and module levels only. The TCB
  Info (steps 17 to 18a), the QE Identity (steps 13a and 13b) and the
  revocation lists (steps 9 and 10) are read.
- **A trusted clock.** `now` is the clock of the client, which makes no
  network call. A client whose clock is set back accepts a list or a TCB
  Info or QE Identity past its `nextUpdate`; a signed bundle of the lists with a floor on their issue
  time is not built.
- **Certificate validity periods.** The check reads no certificate
  `notAfter`.
- **The TD after launch.** RTMR 3 and everything the running system does
  after the measured boot are outside the quote.

## State of the system

- The check runs over a quote given to it. The `NONOSATT` version 6
  document carries no TDX quote, and the NØNOS kernel does not run as a
  TDX guest: it neither accepts its private memory nor makes TDCALLs. A
  quote from a NØNOS guest needs both, and a machine with TDX to run them
  on.
- The check is proved on two quotes recorded on TDX machines, versions 4
  and 5, and refuses a third, version 5 body type 4, as `tdx-body`
  (`userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md`). Each was also
  verified with OpenSSL.
- Under the TCB Info Intel served on 2026-12-10, evaluation 20, neither
  recorded platform is up to date. The version 4 platform grades
  `OutOfDate` (TDX component 3 at 3 where the newest level asks 4; module
  ISVSVN 6 where `TDX_01` asks 11), names INTEL-SA-01192, 01245, 01312
  and 01313, and passes only under `worst_tcb`
  `OutOfDate`. The version 5 platform meets no level (PCK SGX component 8
  at 3 where every level asks 5) and is refused `tdx-tcb-status` under
  every policy. Both quoting enclaves, ISVSVN 6 and 7, are `UpToDate`
  under the QE Identity of the same day.
