# nsh/1 refusals: attestation

This page lists the attestation refusals of the client and the names of the checkers behind them.

### AttestRefusal

The client `Attester` interface refuses by step.

| `AttestRefusal` | Step | Cause |
|---|---|---|
| `Parse` | 1 | The document does not parse as `NONOSATT`. |
| `Version` | 1 | The document is version 4 or older. |
| `Challenge` | 2 | the challenge of the document is not the one given. |
| `Quote` | 3 | Not a quote, wrong `extraData`, or the AK signature fails. |
| `ReleasePcrs` | 5 | PCRs 8 and 9 match no accepted release. |
| `Log` | 5 | The event log does not parse or replay to the quoted PCRs, PCR 4 holds an application that is neither the release loader nor one the enrolment lists, or PCR 14 records a capsule the root of the vendor did not admit. |
| `Dma` | 6 | The IOMMU is not enforcing, a grant is unconfined, or a device can reach all of memory. |
| `Registry` | 7 | The registry does not fold to its root, is not complete, or its `nsh.front` entry is not that of the release. |
| `DeviceProof` | 8 | The policy asks for the device proof and it fails. |
| `Unavailable` | | No attestation checker is available to this build. |

`NonosAttester` maps the checker names onto these:

| Checker names | `AttestRefusal` |
|---|---|
| `format` | `Parse` |
| `version` | `Version` |
| `challenge` | `Challenge` |
| `quote`, `binding`, `signer`, `signature`, `selection`, `pcr-digest` | `Quote` |
| `pcr9`, `pcr8` | `ReleasePcrs` |
| `log`, `replay`, `loader`, `boot-application`, `pcr14`, `path-only`, `developer`, `local-build` | `Log` |
| `dma` | `Dma` |
| `registry`, `registry-complete`, `capsule-count`, `not-vendor`, `network-capsule`, `front` | `Registry` |

The step 4 names and `pcr0` to `pcr7` do not arise through
`NonosAttester`: the client makes those checks itself and reports them as
`EnrolRefusal` and `FirmwarePcrs`.

Implemented in: `userland/nsh_client/src/attest.rs`, `userland/nsh_client/src/nonos.rs`, `userland/nsh_client/src/bin/nsh_verify_record.rs`.

### Attestation checker names

The `NONOSATT` checker refuses with one name per check. The user is shown
`POLICY (<name>)`. The host is told `ABORT(POLICY)`.

| Step | Name | Cause |
|---|---|---|
| 1 | `format` | The document does not parse: short, trailing, oversize, wrong magic, or a value out of range. |
| 1 | `version` | A version other than 5. |
| 2 | `challenge` | Another challenge. |
| 3 | `quote` | `TPMS_ATTEST` does not parse, does not start with `TPM_GENERATED_VALUE`, or is not `TPM_ST_ATTEST_QUOTE`. |
| 3 | `binding` | `extraData` is not the `qualifying_data` of the client. |
| 3 | `signer` | `qualifiedSigner` is not a SHA-256 name. |
| 3 | `signature` | The AK signature does not verify, or is not ECDSA over SHA-256. |
| 3 | `selection` | The quote does not select exactly PCRs 0, 1, 2, 4, 7, 8, 9, 14 in one SHA-256 bank. |
| 3 | `pcr-digest` | the PCR values of the document are not the ones the quote signed. |
| 4 | `enrol` | The certificate does not parse. |
| 4 | `enrol-authority` | It names an authority the policy does not hold. |
| 4 | `enrol-signature` | Either half of the signature of the authority fails. |
| 4 | `enrol-fleet` | Another fleet. |
| 4 | `enrol-host` | Another host name. |
| 4 | `enrol-ak` | Another AK. |
| 4 | `enrol-host-keys` | Other host keys. |
| 4 | `enrol-expired` | `now_ms >= not_after_ms`. |
| 4 | `enrol-revoked` | The policy revoked it. |
| 5 | `pcr9` | PCR 9 is zero or names no accepted release. |
| 5 | `pcr8` | PCR 8 is zero or that of not that release. |
| 5 | `log` | The event log does not parse, or holds an event PCR 4 or PCR 14 may not hold. |
| 5 | `replay` | Replaying the log does not give a quoted PCR among 0, 1, 2, 4, 7, 14. |
| 5 | `boot-application` | PCR 4 holds an application that is neither the loader nor an enrolled boot application. |
| 5 | `loader` | the loader of the release is not among the applications of PCR 4. |
| 5 | `pcr14` | PCR 14 records no capsule. |
| 5 | `path-only` | A capsule of kind 2. |
| 5 | `developer` | A capsule of kind 3. |
| 5 | `local-build` | A capsule of kind 4. |
| 5 | `pcr0`, `pcr1`, `pcr2`, `pcr7` | That firmware PCR is not the enrolled value. |
| 6 | `dma` | DMA is not confined. |
| 7 | `registry` | The entries do not fold to the quoted root. |
| 7 | `registry-complete` | `registry_complete` is not 1. |
| 7 | `capsule-count` | `capsule_count` is not the number of entries. |
| 7 | `not-vendor` | An entry the root of the vendor did not admit. |
| 7 | `network-capsule` | An entry holds Network that is neither the release `nsh.front` nor in its network set. |
| 7 | `front` | Not exactly one Network entry with the release `nsh.front` measurement. |

A client passing the check logs `attest: ok release=<version> pcr9=<hex>`.

Implemented in: `userland/nsh_attest/src/refusal_kind.rs`, `userland/nsh_attest/src/refusal_name.rs`, `userland/nsh_attest/src/refusal_log.rs`, `userland/nsh_attest/src/check.rs`.
