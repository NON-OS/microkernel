# nsh/1 refusals: attestation

This page lists the attestation refusals of the client and the names of the checkers behind them.

### AttestRefusal

The client `Attester` interface refuses by step
([`userland/nsh_client/src/attest.rs:27-64`](../../userland/nsh_client/src/attest.rs#L27-L64 "AttestRefusal")).

| `AttestRefusal` | Step | Cause |
|---|---|---|
| `Parse` | 1 | The document does not parse as `NONOSATT` ([`attest.rs:29`](../../userland/nsh_client/src/attest.rs#L29 "Parse")). |
| `Version` | 1 | The document is not of the one version the checker reads ([`attest.rs:31`](../../userland/nsh_client/src/attest.rs#L31 "Version")). |
| `Challenge` | 2 | the challenge of the document is not the one given ([`attest.rs:33`](../../userland/nsh_client/src/attest.rs#L33 "Challenge")). |
| `Quote` | 3 | Not a quote, wrong `extraData`, or the AK signature fails ([`attest.rs:36`](../../userland/nsh_client/src/attest.rs#L36 "Quote")). |
| `ReleasePcrs` | 5 | PCRs 8 and 9 match no accepted release ([`attest.rs:38`](../../userland/nsh_client/src/attest.rs#L38 "ReleasePcrs")). |
| `Log` | 5 | The event log does not parse ([`attest.rs:40`](../../userland/nsh_client/src/attest.rs#L40 "Log")). |
| `Replay` | 5 | The log does not replay to a quoted PCR ([`attest.rs:42`](../../userland/nsh_client/src/attest.rs#L42 "Replay")). |
| `BootApplication` | 5 | PCR 4 holds an application that is neither the release loader nor one the enrolment lists ([`attest.rs:45`](../../userland/nsh_client/src/attest.rs#L45 "BootApplication")). |
| `Loader` | 5 | The release loader is not among the applications of PCR 4 ([`attest.rs:47`](../../userland/nsh_client/src/attest.rs#L47 "Loader")). |
| `PathOnly` | 5 | PCR 14 records a capsule admitted on its path alone ([`attest.rs:50`](../../userland/nsh_client/src/attest.rs#L50 "PathOnly")). |
| `NotVendor` | 5 | PCR 14 records no capsule, or one the root of the vendor did not admit ([`attest.rs:53`](../../userland/nsh_client/src/attest.rs#L53 "NotVendor")). |
| `Dma` | 6 | The IOMMU is not enforcing, a grant is unconfined, or a device can reach all of memory ([`attest.rs:56`](../../userland/nsh_client/src/attest.rs#L56 "Dma")). |
| `Registry` | 7 | The registry does not fold to its root, is not complete, or its `nsh.front` entry is not that of the release ([`attest.rs:59`](../../userland/nsh_client/src/attest.rs#L59 "Registry")). |
| `DeviceProof` | 8 | The policy asks for the device proof and it fails ([`attest.rs:61`](../../userland/nsh_client/src/attest.rs#L61 "DeviceProof")). |
| `Unavailable` | | No attestation checker is available to this build ([`attest.rs:63`](../../userland/nsh_client/src/attest.rs#L63 "Unavailable")). |

`NonosAttester` maps the checker names onto these
([`userland/nsh_client/src/nonos_refusal.rs:24-46`](../../userland/nsh_client/src/nonos_refusal.rs#L24-L46 "refusal")):

| Checker names | `AttestRefusal` |
|---|---|
| `format` | `Parse` |
| `version` | `Version` |
| `challenge` | `Challenge` |
| `quote`, `binding`, `signer`, `signature`, `selection`, `pcr-digest` | `Quote` |
| `pcr9`, `pcr8` | `ReleasePcrs` |
| `log` | `Log` |
| `replay` | `Replay` |
| `boot-application` | `BootApplication` |
| `loader` | `Loader` |
| `path-only` | `PathOnly` |
| `pcr14`, `developer`, `local-build` | `NotVendor` |
| `dma` | `Dma` |
| `registry`, `registry-complete`, `capsule-count`, `not-vendor`, `network-capsule`, `front` | `Registry` |

The step 4 names and `pcr0` to `pcr7` do not arise through
`NonosAttester`: the client makes those checks itself and reports them as
`EnrolRefusal` and `FirmwarePcrs` ([`nonos.rs:17-22`](../../userland/nsh_client/src/nonos.rs#L17-L22 "NONOSATT"), [`nonos_refusal.rs:44-45`](../../userland/nsh_client/src/nonos_refusal.rs#L44-L45 "EnrolFormat")).
`nsh-verify-record` as built links no `NONOSATT` reader and refuses every
document as `Unavailable` ([`nsh_verify_record.rs:19-33`](../../userland/nsh_client/src/bin/nsh_verify_record.rs#L19-L33 "Unavailable")).

Implemented in: [`userland/nsh_client/src/attest.rs:27`](../../userland/nsh_client/src/attest.rs#L27 "AttestRefusal"), [`userland/nsh_client/src/nonos.rs:35`](../../userland/nsh_client/src/nonos.rs#L35 "NonosAttester"), [`userland/nsh_client/src/bin/nsh_verify_record.rs:25`](../../userland/nsh_client/src/bin/nsh_verify_record.rs#L25 "NoReader").

### Attestation checker names

The `NONOSATT` checker refuses with one name per check
([`userland/nsh_attest/src/refusal_name.rs:24-66`](../../userland/nsh_attest/src/refusal_name.rs#L24-L66 "name")). The user is shown
`POLICY (<name>)` ([`refusal_name.rs:70-74`](../../userland/nsh_attest/src/refusal_name.rs#L70-L74 "POLICY")). The host is told `ABORT(POLICY)` ([`refusal.rs:19-20`](../../userland/nsh_attest/src/refusal.rs#L19-L20 "ABORT")).
The checks run in the order of [`check.rs:39-46`](../../userland/nsh_attest/src/check.rs#L39-L46 "challenge").

| Step | Name | Cause |
|---|---|---|
| 1 | `format` | The document does not parse: short, trailing, oversize, wrong magic, or a value out of range ([`refusal.rs:24-34`](../../userland/nsh_attest/src/refusal.rs#L24-L34 "FormatFault")). |
| 1 | `version` | A version other than 6 ([`consts.rs:25`](../../userland/nsh_attest/src/consts.rs#L25 "DOC_VERSION"), [`doc/parse.rs:37-38`](../../userland/nsh_attest/src/doc/parse.rs#L37-L38 "DOC_VERSION")). |
| 2 | `challenge` | Another challenge ([`refusal_kind.rs:25`](../../userland/nsh_attest/src/refusal_kind.rs#L25 "Challenge")). |
| 3 | `quote` | `TPMS_ATTEST` does not parse, does not start with `TPM_GENERATED_VALUE`, or is not `TPM_ST_ATTEST_QUOTE` ([`quote/attest.rs:30-37`](../../userland/nsh_attest/src/quote/attest.rs#L30-L37 "TPM_GENERATED")). |
| 3 | `binding` | `extraData` is not the `qualifying_data` of the client ([`quote/check.rs:43`](../../userland/nsh_attest/src/quote/check.rs#L43 "Binding")). |
| 3 | `signer` | `qualifiedSigner` is not a SHA-256 name ([`quote/check.rs:46`](../../userland/nsh_attest/src/quote/check.rs#L46 "Signer")). |
| 3 | `signature` | The AK signature does not verify, or is not ECDSA over SHA-256 ([`quote/check.rs:50`](../../userland/nsh_attest/src/quote/check.rs#L50 "Signature"), [`quote/sig.rs:43`](../../userland/nsh_attest/src/quote/sig.rs#L43 "TPM_ALG_ECDSA")). |
| 3 | `selection` | The quote does not select exactly PCRs 0, 1, 2, 4, 7, 8, 9, 14 in one SHA-256 bank ([`consts.rs:30`](../../userland/nsh_attest/src/consts.rs#L30 "QUOTED_PCRS_V4"), [`quote/check.rs:55`](../../userland/nsh_attest/src/quote/check.rs#L55 "Selection")). |
| 3 | `pcr-digest` | the PCR values of the document are not the ones the quote signed ([`quote/check.rs:58`](../../userland/nsh_attest/src/quote/check.rs#L58 "PcrDigest")). |
| 4 | `enrol` | The certificate does not parse ([`steps/enrol.rs:35`](../../userland/nsh_attest/src/steps/enrol.rs#L35 "EnrolFormat")). |
| 4 | `enrol-authority` | It names an authority the policy does not hold ([`steps/enrol.rs:36`](../../userland/nsh_attest/src/steps/enrol.rs#L36 "EnrolAuthority")). |
| 4 | `enrol-signature` | Either half of the signature of the authority fails ([`steps/enrol.rs:38-41`](../../userland/nsh_attest/src/steps/enrol.rs#L38-L41 "verify")). |
| 4 | `enrol-fleet` | Another fleet ([`steps/enrol.rs:44`](../../userland/nsh_attest/src/steps/enrol.rs#L44 "EnrolFleet")). |
| 4 | `enrol-host` | Another host name ([`steps/enrol.rs:45`](../../userland/nsh_attest/src/steps/enrol.rs#L45 "EnrolHost")). |
| 4 | `enrol-ak` | Another AK ([`steps/enrol.rs:46`](../../userland/nsh_attest/src/steps/enrol.rs#L46 "EnrolAk")). |
| 4 | `enrol-host-keys` | Other host keys ([`steps/enrol.rs:47`](../../userland/nsh_attest/src/steps/enrol.rs#L47 "EnrolHostKeys")). |
| 4 | `enrol-expired` | `now_ms >= not_after_ms` ([`steps/enrol.rs:48`](../../userland/nsh_attest/src/steps/enrol.rs#L48 "EnrolExpired")). |
| 4 | `enrol-revoked` | The policy revoked it ([`steps/enrol.rs:49`](../../userland/nsh_attest/src/steps/enrol.rs#L49 "EnrolRevoked")). |
| 5 | `pcr9` | PCR 9 is zero or names no accepted release ([`steps/release.rs:26-27`](../../userland/nsh_attest/src/steps/release.rs#L26-L27 "Pcr9")). |
| 5 | `pcr8` | PCR 8 is zero or not that of that release ([`steps/release.rs:28-29`](../../userland/nsh_attest/src/steps/release.rs#L28-L29 "Pcr8")). |
| 5 | `log` | The event log does not parse, or holds an event PCR 4 or PCR 14 may not hold ([`refusal_log.rs:34-46`](../../userland/nsh_attest/src/refusal_log.rs#L34-L46 "PCR")). |
| 5 | `replay` | Replaying the log does not give a quoted PCR among 0, 1, 2, 4, 7, 14 ([`consts.rs:36`](../../userland/nsh_attest/src/consts.rs#L36 "REPLAYED_PCRS"), [`steps/log.rs:35`](../../userland/nsh_attest/src/steps/log.rs#L35 "Replay")). |
| 5 | `boot-application` | PCR 4 holds an application that is neither the loader nor an enrolled boot application ([`steps/log.rs:40`](../../userland/nsh_attest/src/steps/log.rs#L40 "BootApplication")). |
| 5 | `loader` | the loader of the release is not among the applications of PCR 4 ([`steps/log.rs:44`](../../userland/nsh_attest/src/steps/log.rs#L44 "Loader")). |
| 5 | `pcr14` | PCR 14 records no capsule ([`steps/capsules.rs:30`](../../userland/nsh_attest/src/steps/capsules.rs#L30 "None")). |
| 5 | `path-only` | A capsule of kind 2 ([`log/admitted.rs:36`](../../userland/nsh_attest/src/log/admitted.rs#L36 "PathOnly"), [`steps/capsules.rs:34`](../../userland/nsh_attest/src/steps/capsules.rs#L34 "PathOnly")). |
| 5 | `developer` | A capsule of kind 3 ([`steps/capsules.rs:35`](../../userland/nsh_attest/src/steps/capsules.rs#L35 "Developer")). |
| 5 | `local-build` | A capsule of kind 4 ([`steps/capsules.rs:36`](../../userland/nsh_attest/src/steps/capsules.rs#L36 "LocalBuild")). |
| 5 | `pcr0`, `pcr1`, `pcr2`, `pcr7` | That firmware PCR is not the enrolled value ([`steps/firmware.rs:29`](../../userland/nsh_attest/src/steps/firmware.rs#L29 "Firmware")). |
| 6 | `dma` | DMA is not confined ([`steps/dma.rs:24-28`](../../userland/nsh_attest/src/steps/dma.rs#L24-L28 "dma")). |
| 7 | `registry` | The entries do not fold to the quoted root, or do not give the release set the quote bound ([`steps/registry.rs:66`](../../userland/nsh_attest/src/steps/registry.rs#L66 "Registry")). |
| 7 | `registry-complete` | `registry_complete` is not 1 ([`steps/registry.rs:68-69`](../../userland/nsh_attest/src/steps/registry.rs#L68-L69 "registry_complete")). |
| 7 | `capsule-count` | `capsule_count` is not the number of entries ([`steps/registry.rs:71-72`](../../userland/nsh_attest/src/steps/registry.rs#L71-L72 "capsule_count")). |
| 7 | `not-vendor` | An entry the root of the vendor did not admit ([`steps/registry.rs:75`](../../userland/nsh_attest/src/steps/registry.rs#L75 "NotVendor")). |
| 7 | `network-capsule` | An entry holds Network that is neither the release `nsh.front` nor in its network set ([`steps/registry.rs:81`](../../userland/nsh_attest/src/steps/registry.rs#L81 "NetworkCapsule")). |
| 7 | `front` | Not exactly one Network entry with the release `nsh.front` measurement ([`steps/registry.rs:85`](../../userland/nsh_attest/src/steps/registry.rs#L85 "Front")). |

A passing check returns a `Verdict`: the release, PCR 9, the registry root
and the AK ([`check.rs:26-31`](../../userland/nsh_attest/src/check.rs#L26-L31 "Verdict")).

Implemented in: [`userland/nsh_attest/src/refusal_kind.rs:19`](../../userland/nsh_attest/src/refusal_kind.rs#L19 "Refusal"), [`userland/nsh_attest/src/refusal_name.rs:24`](../../userland/nsh_attest/src/refusal_name.rs#L24 "name"), [`userland/nsh_attest/src/refusal_log.rs:20`](../../userland/nsh_attest/src/refusal_log.rs#L20 "LogFault"), [`userland/nsh_attest/src/check.rs:33`](../../userland/nsh_attest/src/check.rs#L33 "check").
