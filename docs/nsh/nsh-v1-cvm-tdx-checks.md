# nsh/1 and Intel TDX: the checks

This page covers the checks the client runs in order, its TDX policy, what the check does not establish, and the state of the system.

## What the client checks, in order

The TD report is judged only after the quote signature has verified under
an attestation key a genuine quoting enclave vouched for
([`userland/nsh_cvm/src/tdx/check.rs:54`](../../userland/nsh_cvm/src/tdx/check.rs#L54 "check")). The refusal names are [`userland/nsh_cvm/src/tdx/refusal.rs:52`](../../userland/nsh_cvm/src/tdx/refusal.rs#L52 "Format").

| # | Check | Refusal |
|---|---|---|
| 1 | The quote is 48 bytes to 16 KiB, its parts fit, and nothing trails ([`userland/nsh_cvm/src/tdx/quote.rs:66`](../../userland/nsh_cvm/src/tdx/quote.rs#L66 "MAX_QUOTE")). | `tdx-format` |
| 2 | The version is 4 or 5 ([`userland/nsh_cvm/src/tdx/quote.rs:70`](../../userland/nsh_cvm/src/tdx/quote.rs#L70 "version")). | `tdx-version` |
| 3 | The attestation key type is ECDSA P-256 ([`userland/nsh_cvm/src/tdx/quote.rs:73`](../../userland/nsh_cvm/src/tdx/quote.rs#L73 "ECDSA_P256")). | `tdx-key-type` |
| 4 | The TEE type is TDX ([`userland/nsh_cvm/src/tdx/quote.rs:76`](../../userland/nsh_cvm/src/tdx/quote.rs#L76 "TEE_TDX")). | `tdx-tee` |
| 5 | The QE vendor id is the one Intel uses ([`userland/nsh_cvm/src/tdx/quote.rs:79`](../../userland/nsh_cvm/src/tdx/quote.rs#L79 "INTEL_QE_VENDOR")). | `tdx-qe-vendor` |
| 6 | A version 5 body is type 2 or 3 at its size ([`userland/nsh_cvm/src/tdx/quote.rs:87`](../../userland/nsh_cvm/src/tdx/quote.rs#L87 "TD10_LEN")). | `tdx-body` |
| 7 | The certification data is type 6 holding type 5, each size exact ([`userland/nsh_cvm/src/tdx/check.rs:67`](../../userland/nsh_cvm/src/tdx/check.rs#L67 "sigdata")). | `tdx-cert-data` |
| 8 | The PCK chain parses as strict PEM, the intermediate is signed by the pinned root and the PCK certificate by the intermediate (ECDSA P-256 with SHA-256), each named as Intel names them and each covering the time of the check from its `notBefore` to its `notAfter`, and the PCK certificate carries the SGX extension with all of TCB components 1 to 16, the PCE SVN and the FMSPC ([`userland/nsh_cvm/src/tdx/pck.rs:49`](../../userland/nsh_cvm/src/tdx/pck.rs#L49 "check"), [`userland/nsh_cvm/src/tdx/pck.rs:43`](../../userland/nsh_cvm/src/tdx/pck.rs#L43 "current")). | `tdx-pck-chain` |
| 9 | The Intel SGX Root CA list and the list of the PCK CA that issued the PCK certificate are each held by the policy, signed by that issuer (ECDSA P-256 with SHA-256), named as its issuer, and cover the time of the check. A list failing any of these is not read ([`userland/nsh_cvm/src/tdx/pck.rs:66`](../../userland/nsh_cvm/src/tdx/pck.rs#L66 "judge")). | `tdx-revocation` |
| 10 | The root list does not name the PCK CA, and the PCK CA list does not name the PCK certificate. | `tdx-revoked` |
| 11 | The QE report is signed by the PCK key ([`userland/nsh_cvm/src/tdx/check.rs:71`](../../userland/nsh_cvm/src/tdx/check.rs#L71 "QeSignature")). | `tdx-qe-signature` |
| 12 | The QE report data is SHA-256 of the attestation key and the QE authentication data, then 32 zero bytes ([`userland/nsh_cvm/src/tdx/check.rs:74`](../../userland/nsh_cvm/src/tdx/check.rs#L74 "bound")). | `tdx-qe-binding` |
| 13 | The QE is the Intel TDX quoting enclave (MRSIGNER and ISVPRODID above), not in debug mode, at the lowest ISVSVN of the policy or above ([`userland/nsh_cvm/src/tdx/check.rs:83`](../../userland/nsh_cvm/src/tdx/check.rs#L83 "INTEL_QE_MRSIGNER")). | `tdx-qe-identity` |
| 13a | The QE Identity of the policy is signed like the TCB Info (step 17) under the same chain, is `TD_QE` version 2, and is current at the time of the check at the lowest evaluation number of the policy or above ([`userland/nsh_cvm/src/tdx/tcb/qe.rs:68`](../../userland/nsh_cvm/src/tdx/tcb/qe.rs#L68 "open_qe")). | `tdx-qe-collateral` |
| 13b | The QE matches the QE Identity (MRSIGNER, ISVPRODID, MISCSELECT and ATTRIBUTES under their masks), and the first QE Identity level whose ISVSVN it meets has a grade the policy admits. That grade joins the TCB grade of the verdict ([`userland/nsh_cvm/src/tdx/tcb/qe.rs:85`](../../userland/nsh_cvm/src/tdx/tcb/qe.rs#L85 "qe_grade"), [`userland/nsh_cvm/src/tdx/check.rs:99`](../../userland/nsh_cvm/src/tdx/check.rs#L99 "qe_grade")). | `tdx-qe-identity` |
| 13c | No advisory that QE Identity level names (`advisoryIDs`, `INTEL-SA-<number>`) is one the policy refuses ([`userland/nsh_cvm/src/tdx/tcb/qe.rs:103`](../../userland/nsh_cvm/src/tdx/tcb/qe.rs#L103 "qe_judge")). Its advisories join those of the verdict (step 18a); more than one verdict can hold, 64, is refused `tdx-qe-identity` ([`userland/nsh_cvm/src/tdx/advisory.rs:86`](../../userland/nsh_cvm/src/tdx/advisory.rs#L86 "join_qe"), [`userland/nsh_cvm/src/tdx/advisory.rs:25`](../../userland/nsh_cvm/src/tdx/advisory.rs#L25 "ADVISORIES_MAX")). | `tdx-tcb-advisory` |
| 14 | The quote signature verifies under the attestation key, over the header and the body ([`userland/nsh_cvm/src/tdx/check.rs:96`](../../userland/nsh_cvm/src/tdx/check.rs#L96 "Signature")). | `tdx-signature` |
| 15 | TEE_TCB_SVN, and the TCB components and PCE SVN of the PCK, are each at least the policy minimum ([`userland/nsh_cvm/src/tdx/fields.rs:61`](../../userland/nsh_cvm/src/tdx/fields.rs#L61 "TcbLow")). | `tdx-tcb-low` |
| 16 | MRSIGNERSEAM and the SEAM attributes are zero: the TDX module is the one Intel signs ([`userland/nsh_cvm/src/tdx/fields.rs:66`](../../userland/nsh_cvm/src/tdx/fields.rs#L66 "Seam")). | `tdx-seam` |
| 17 | The TCB Info of the policy is signed (ECDSA P-256 with SHA-256, over the exact bytes of its `tcbInfo` value) by the Intel SGX TCB Signing certificate, which the pinned root signed, which covers the time of the check, and which no Intel SGX Root CA list of step 9 names (with no such list, neither the TCB Info nor the QE Identity is read); it is TCB Info version 3 for TDX, for the FMSPC of the PCK, issued at or before the time of the check and before its `nextUpdate`, at the lowest evaluation number of the policy or above. It is read as strict JSON: no escapes, fractions, duplicate names or trailing bytes, 64 KiB and 12 levels deep at most ([`userland/nsh_cvm/src/tdx/tcb/open.rs:52`](../../userland/nsh_cvm/src/tdx/tcb/open.rs#L52 "admitted"), [`userland/nsh_cvm/src/tdx/tcb/open.rs:86`](../../userland/nsh_cvm/src/tdx/tcb/open.rs#L86 "open"), [`userland/nsh_cvm/src/json/value.rs:27`](../../userland/nsh_cvm/src/json/value.rs#L27 "MAX_DOC"), [`userland/nsh_cvm/src/json/value.rs:29`](../../userland/nsh_cvm/src/json/value.rs#L29 "MAX_DEPTH")). | `tdx-tcb-info` |
| 18 | The TCB grade is accepted. The platform level is the first, in the order Intel lists them, whose SGX components and PCE SVN the PCK meets and whose TDX components TEE_TCB_SVN meets, from the third when the module major version (TEE_TCB_SVN byte 1) is not 0. For such a module, the `TDX_<major>` identity must match MRSIGNERSEAM and the masked SEAM attributes, and its level is the first whose ISVSVN TEE_TCB_SVN byte 0 meets. The grade is the worse of the two: `UpToDate`, `OutOfDate`, or, for any other status or no level met, unaccepted, which no policy admits ([`userland/nsh_cvm/src/tdx/tcb/level.rs:46`](../../userland/nsh_cvm/src/tdx/tcb/level.rs#L46 "grade"), [`userland/nsh_cvm/src/tdx/fields.rs:80`](../../userland/nsh_cvm/src/tdx/fields.rs#L80 "TcbStatus")). | `tdx-tcb-status` |
| 18a | No advisory the platform and module levels name (`advisoryIDs`, `INTEL-SA-<number>`) is one the policy refuses ([`userland/nsh_cvm/src/tdx/fields.rs:83`](../../userland/nsh_cvm/src/tdx/fields.rs#L83 "TcbAdvisory")). The verdict carries these and those of the QE (step 13c). | `tdx-tcb-advisory` |
| 19 | The DEBUG bit of the TD attributes is clear ([`userland/nsh_cvm/src/tdx/fields.rs:85`](../../userland/nsh_cvm/src/tdx/fields.rs#L85 "TD_DEBUG")). | `tdx-debug` |
| 20 | REPORTDATA is the one this handshake asks for, compared in constant time ([`userland/nsh_cvm/src/tdx/fields.rs:88`](../../userland/nsh_cvm/src/tdx/fields.rs#L88 "ct_eq")). | `tdx-report-data` |
| 21 | MRTD and RTMR 0, 1 and 2 are together an accepted release ([`userland/nsh_cvm/src/tdx/fields.rs:95`](../../userland/nsh_cvm/src/tdx/fields.rs#L95 "Measurement")). | `tdx-measurement` |
| 22 | MRCONFIGID, MROWNER and MROWNERCONFIG are the ones the policy names ([`userland/nsh_cvm/src/tdx/fields.rs:98`](../../userland/nsh_cvm/src/tdx/fields.rs#L98 "Config")). | `tdx-config` |

A passed check gives the quote version, TEE_TCB_SVN, the FMSPC of the
platform, the TCB grade, the Intel advisories its levels name, the index of the accepted release, and RTMR 3, which the running
system extends and the check reports without comparing
([`userland/nsh_cvm/src/tdx/fields.rs:101`](../../userland/nsh_cvm/src/tdx/fields.rs#L101 "TdxVerdict")).

## The TDX policy of the client

The policy is [`userland/nsh_cvm/src/tdx/policy.rs:34`](../../userland/nsh_cvm/src/tdx/policy.rs#L34 "TdxPolicy").

| Item | Rule |
|---|---|
| releases | Each accepted release as MRTD with RTMR 0, 1 and 2. |
| config | MRCONFIGID, MROWNER and MROWNERCONFIG, as the launch must set them. |
| `min_tee_tcb_svn` | The lowest TEE_TCB_SVN, byte by byte. |
| `min_sgx_tcb` | The lowest PCK TCB components and PCE SVN. |
| `min_qe_svn` | The lowest ISVSVN of the quoting enclave. |
| `crls` | Intel revocation lists, DER: the SGX Root CA list (`certificates.trustedservices.intel.com/IntelSGXRootCA.der`) and the PCK Platform and Processor CA lists (`api.trustedservices.intel.com/sgx/certification/v4/pckcrl?ca=platform` and `ca=processor`, `encoding=der`). On 2026-12-09 the Platform CA list revoked 57 PCK certificates and the Processor CA list 13 ([`userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md:10`](../../userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md#L10 "crl")). |
| `now` | The time of the check, seconds since 1970, from the clock of the client. |
| `tcb_info`, `tcb_chain` | The TCB Info for the FMSPC of the platform, as `api.trustedservices.intel.com/tdx/certification/v4/tcb?fmspc=` serves it, and the PEM chain from its `TCB-Info-Issuer-Chain` header. On 2026-12-10 each file ran 30 days at evaluation 20 ([`userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md:11`](../../userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md#L11 "collateral")). |
| `qe_identity` | The QE Identity, as `api.trustedservices.intel.com/tdx/certification/v4/qe/identity` serves it; its `SGX-Enclave-Identity-Issuer-Chain` header carries the same chain. On 2026-12-10 it ran 30 days at evaluation 20 with one level, ISVSVN 4, `UpToDate` ([`userland/nsh_cvm_proofs/src/tests/tdx_qe_identity.rs:45`](../../userland/nsh_cvm_proofs/src/tests/tdx_qe_identity.rs#L45 "levels")). |
| `min_tcb_evaluation` | The lowest `tcbEvaluationDataNumber` the TCB Info and the QE Identity may carry, so a client never takes an older file. |
| `refused_advisories` | Intel advisory numbers the client refuses a platform, module or QE to be open to, whatever the grade. |
| `worst_tcb` | `UpToDate` or `OutOfDate`: the worst grade admitted, for the platform, the module and the QE alike. |

## What the check does not establish

- **A trusted clock.** `now` is the clock of the client, which makes no
  network call. A client whose clock is set back accepts a list or a TCB
  Info or QE Identity past its `nextUpdate`; a signed bundle of the lists with a floor on their issue
  time is not built.
- **Validity of the pinned root.** The PCK CA, the PCK certificate and
  the TCB Signing certificate must each cover the time of the check (steps
  8 and 17; [`userland/nsh_cvm/src/tdx/tcb/open.rs:37`](../../userland/nsh_cvm/src/tdx/tcb/open.rs#L37 "signer_key")); the
  pinned Intel SGX Root CA is trusted by pin, and its own validity period
  is not read.
- **The TD after launch.** RTMR 3 and everything the running system does
  after the measured boot are outside the quote.

## State of the system

- The check runs over a quote given to it ([`userland/nsh_cvm/src/tdx/check.rs:54`](../../userland/nsh_cvm/src/tdx/check.rs#L54 "check")). The `NONOSATT` version 6
  document carries no TDX quote ([`userland/nsh_attest/src/doc/parse.rs:43`](../../userland/nsh_attest/src/doc/parse.rs#L43 "body")), and the NØNOS kernel does not run as a
  TDX guest: it neither accepts its private memory nor makes TDCALLs. A
  quote from a NØNOS guest needs both, and a machine with TDX to run them
  on.
- The check is proved on two quotes recorded on TDX machines, versions 4
  and 5, and refuses a third, version 5 body type 4, as `tdx-body`
  ([`userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md:7`](../../userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md#L7 "v4"), [`userland/nsh_cvm_proofs/src/tests/tdx_accept.rs:35`](../../userland/nsh_cvm_proofs/src/tests/tdx_accept.rs#L35 "the_version_5_quote_stops_at_the_tcb_level")). Each was also
  verified with OpenSSL ([`userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md:22`](../../userland/nsh_cvm_proofs/vectors/tdx/SOURCES.md#L22 "OpenSSL")).
- Under the TCB Info Intel served on 2026-12-10, evaluation 20, neither
  recorded platform is up to date. The version 4 platform grades
  `OutOfDate` (TDX component 3 at 3 where the newest level asks 4; module
  ISVSVN 6 where `TDX_01` asks 11; [`userland/nsh_cvm_proofs/src/tests/tdx_accept.rs:30`](../../userland/nsh_cvm_proofs/src/tests/tdx_accept.rs#L30 "tee_tcb_svn")), names INTEL-SA-01192, 01245, 01312
  and 01313 ([`userland/nsh_cvm_proofs/src/tests/tdx_advisory.rs:30`](../../userland/nsh_cvm_proofs/src/tests/tdx_advisory.rs#L30 "advisories")), and passes only under `worst_tcb`
  `OutOfDate` ([`userland/nsh_cvm_proofs/src/tests/tdx_tcb_info.rs:99`](../../userland/nsh_cvm_proofs/src/tests/tdx_tcb_info.rs#L99 "neither_recorded_platform_is_up_to_date")). The version 5 platform meets no level (PCK SGX component 8
  at 3 where every level asks 5) and is refused `tdx-tcb-status` under
  every policy. Both quoting enclaves are `UpToDate`
  under the QE Identity of the same day
  ([`userland/nsh_cvm_proofs/src/tests/tdx_qe_identity.rs:64`](../../userland/nsh_cvm_proofs/src/tests/tdx_qe_identity.rs#L64 "the_recorded_enclaves_are_up_to_date_and_each_field_counts")).
