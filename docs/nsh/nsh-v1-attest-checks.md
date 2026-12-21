# nsh/1 host attestation: the signature, the challenge and the document

This page covers the host signature, the challenge, the order in which the client runs its checks, and step 1 on the document.

## The host signature

Before step 1, the client verifies the signature of the host keys over the
transcript
([`userland/nsh_client/src/client/proof.rs:43`](../../userland/nsh_client/src/client/proof.rs#L43 "labelled")):

```
SHA-512("nsh/1 host-sig\0" || TH(HOST_PROOF without its signatures))
```

The label is `nsh/1 host-sig\0`
([`userland/nsh_crypto/src/labels.rs:41`](../../userland/nsh_crypto/src/labels.rs#L41 "HostSig")), hashed with SHA-512
([`userland/nsh_crypto/src/labels.rs:55`](../../userland/nsh_crypto/src/labels.rs#L55 "labelled")). Both halves must verify
under the host key carried in `HOST_PROOF`
([`userland/nsh_attest/src/evidence_verify.rs:44`](../../userland/nsh_attest/src/evidence_verify.rs#L44 "ed")). No
other check runs over parts the host keys have not been shown to sign: the
client calls the host check only after the signature passes
([`userland/nsh_client/src/client/proof.rs:44`](../../userland/nsh_client/src/client/proof.rs#L44 "hybrid")).

## The challenge

The document must carry, as its challenge, the 32 bytes:

```
challenge = SHA-256("nsh/1 attest\0" || TH(SERVER_HELLO) || H(host keys))
H(host keys) = SHA-512(host Ed25519 key || host ML-DSA-65 key)
```

- `TH(SERVER_HELLO)` covers both randoms and the X-Wing exchange, so a
  document made for another session is refused.
- `H(host keys)` names the host keys, so a document made for another key
  is refused.
- The client reads the challenge from the document itself, at its fixed
  place, and compares it in constant time
  ([`userland/nsh_client/src/host_check.rs:46`](../../userland/nsh_client/src/host_check.rs#L46 "in_doc")).

The challenge is built in
[`userland/nsh_crypto/src/challenge.rs:23`](../../userland/nsh_crypto/src/challenge.rs#L23 "attest_challenge") and `H(host keys)` in
[`userland/nsh_crypto/src/challenge.rs:33`](../../userland/nsh_crypto/src/challenge.rs#L33 "key_digest"); `nsh_attest` checks it in
[`userland/nsh_attest/src/steps/challenge.rs:26`](../../userland/nsh_attest/src/steps/challenge.rs#L26 "challenge"). Vector:
[`userland/nsh_crypto_proofs/vectors/schedule.txt:15`](../../userland/nsh_crypto_proofs/vectors/schedule.txt#L15 "challenge").

## What the client checks, in order

| Step | Check | Refusal names |
|---|---|---|
| 1 | The document parses as `NONOSATT` version 6. Any other version is refused, versions 3 to 5 included. | `format`, `version` |
| 2 | The challenge of the document is that of this handshake. | `challenge` |
| 3 | The quote is a TPM quote, binds the challenge of the document, registry root, release set and DMA posture, is signed by the AK of the document, selects exactly the eight PCRs, and its digest covers the PCR values of the document. | `quote`, `binding`, `signer`, `signature`, `selection`, `pcr-digest` |
| 4 | The enrolment certificate: the fleet authority signed it, for this fleet, host, AK and host keys; it has not run out; it is not revoked. | `enrol`, `enrol-authority`, `enrol-signature`, `enrol-fleet`, `enrol-host`, `enrol-ak`, `enrol-host-keys`, `enrol-expired`, `enrol-revoked` |
| 5 | The boot chain: PCR 9 names an accepted release, PCR 8 is that of the release, the event log replays to the quoted PCRs, PCR 4 holds the loader of the release and only enrolled boot applications, PCR 14 records only vendor-admitted capsules, and PCRs 0, 1, 2 and 7 are the enrolled values. | `pcr9`, `pcr8`, `log`, `replay`, `boot-application`, `loader`, `pcr14`, `path-only`, `developer`, `local-build`, `pcr0`, `pcr1`, `pcr2`, `pcr7` |
| 6 | Device DMA is confined. | `dma` |
| 7 | The registry entries fold to the quoted root and give the quoted release set, the registry is complete, the count matches, every entry is vendor-admitted, and every entry holding Network belongs to the release: its `nsh.front`, exactly once, or one of its network stack. | `registry`, `registry-complete`, `capsule-count`, `not-vendor`, `network-capsule`, `front` |
| 8 | The device proof, when the client policy asks for it. | |

The names are those of
[`userland/nsh_attest/src/refusal_name.rs:24`](../../userland/nsh_attest/src/refusal_name.rs#L24 "name"). Step 3 is
[`userland/nsh_attest/src/steps/quote.rs:26`](../../userland/nsh_attest/src/steps/quote.rs#L26 "quote"), step 4
[`userland/nsh_attest/src/steps/enrol.rs:29`](../../userland/nsh_attest/src/steps/enrol.rs#L29 "enrol"), step 5
[`userland/nsh_attest/src/steps/release.rs:24`](../../userland/nsh_attest/src/steps/release.rs#L24 "release"),
[`userland/nsh_attest/src/steps/log.rs:31`](../../userland/nsh_attest/src/steps/log.rs#L31 "log"),
[`userland/nsh_attest/src/steps/capsules.rs:28`](../../userland/nsh_attest/src/steps/capsules.rs#L28 "capsules") and
[`userland/nsh_attest/src/steps/firmware.rs:26`](../../userland/nsh_attest/src/steps/firmware.rs#L26 "firmware"), step 6
[`userland/nsh_attest/src/steps/dma.rs:24`](../../userland/nsh_attest/src/steps/dma.rs#L24 "dma") and step 7
[`userland/nsh_attest/src/steps/registry.rs:62`](../../userland/nsh_attest/src/steps/registry.rs#L62 "registry").

Within step 5 the checks run in the order: PCR 9, PCR 8, the log and its
replay, the applications of PCR 4, the loader, the capsules of PCR 14, then the
firmware PCRs ([`userland/nsh_attest/src/steps/release.rs:26`](../../userland/nsh_attest/src/steps/release.rs#L26 "pcr9"),
[`userland/nsh_attest/src/steps/log.rs:32`](../../userland/nsh_attest/src/steps/log.rs#L32 "replay")).

The step numbers are fixed. The order in which the checks run differs
between the two implementations. Either way, the first failure ends the
session with `ABORT(POLICY)`.

| Implementation | Order |
|---|---|
| `nsh_attest::check` ([check.rs:38](../../userland/nsh_attest/src/check.rs#L38 "parse")) | 1, 2, 3, 4, 5 (release, log, PCR 14, firmware PCRs), 6, 7 |
| `nsh_client` with `NonosAttester` ([nonos.rs:43](../../userland/nsh_client/src/nonos.rs#L43 "parse"), [host_check.rs:44](../../userland/nsh_client/src/host_check.rs#L44 "quoted")) | host signature, 1, 2, 3, 5 (release, log, PCR 14), 6, 7, the challenge read again, 4, 5 (firmware PCRs) |

> **Not settled by the code:** step 8, the device proof. The code names
> the step and its refusal (`AttestRefusal::DeviceProof`,
> [`userland/nsh_client/src/attest.rs:61`](../../userland/nsh_client/src/attest.rs#L61 "DeviceProof")), and no checker
> implements it. Its content and the policy field that asks for it are not
> defined.

### Step 1: the document

The document is read exactly as [nonosatt-v6.md](nonosatt-v6.md) lays it
out. These layout rules are part of step 1
([`userland/nsh_attest/src/doc/parse.rs:28`](../../userland/nsh_attest/src/doc/parse.rs#L28 "parse")):

- Big-endian. Every length is capped. Nothing may trail
  ([`userland/nsh_attest/src/read.rs:44`](../../userland/nsh_attest/src/read.rs#L44 "finish")).
- The whole document is at most 1 114 112 bytes
  ([`userland/nsh_attest/src/consts.rs:27`](../../userland/nsh_attest/src/consts.rs#L27 "MAX_DOC")).
- Flags (`registry_complete`, `iommu_enforcing`) are 0 or 1
  ([`userland/nsh_attest/src/read_fields.rs:40`](../../userland/nsh_attest/src/read_fields.rs#L40 "flag")).
- `iommu_vendor` is at most 4
  ([`userland/nsh_attest/src/doc/parse.rs:50`](../../userland/nsh_attest/src/doc/parse.rs#L50 "IOMMU_APPLE_DART")).
- `pcr_count` is exactly 8, with indices 0, 1, 2, 4, 7, 8, 9, 14 in that order
  ([`userland/nsh_attest/src/consts.rs:30`](../../userland/nsh_attest/src/consts.rs#L30 "QUOTED_PCRS_V4")).
- `log` is 0 to 1 048 576 bytes
  ([`userland/nsh_attest/src/doc/parse.rs:66`](../../userland/nsh_attest/src/doc/parse.rs#L66 "MAX_LOG")). An empty log parses here and is refused
  in step 5 as `log`, since it has no header event
  ([`userland/nsh_attest/src/log/header.rs:29`](../../userland/nsh_attest/src/log/header.rs#L29 "header")).
- `attest` is 1 to 1024 bytes. `signature` is 1 to 72 bytes
  ([`userland/nsh_attest/src/consts.rs:45`](../../userland/nsh_attest/src/consts.rs#L45 "MAX_SIG")).
- `ak_public` is exactly 64 bytes
  ([`userland/nsh_attest/src/consts.rs:47`](../../userland/nsh_attest/src/consts.rs#L47 "AK_LEN")).
- The version is read before any field after it. A version other than 6
  is refused as `version`
  ([`userland/nsh_attest/src/doc/parse.rs:37`](../../userland/nsh_attest/src/doc/parse.rs#L37 "DOC_VERSION")).
