# nsh/1 host attestation

The client checks the host before it sends any credential. The checks run
over the `HOST_PROOF` frame ([nsh-v1-wire.md](nsh-v1-wire.md)): the host
keys, the enrolment certificate, the `NONOSATT` version 6 document
([nonosatt-v6.md](nonosatt-v6.md)) and the registry entries.

- The first failed check ends the session with `ABORT(POLICY)`. The host is
  told nothing more.
- The user is shown `POLICY (<name>)`, where `<name>` names the check that
  failed ([nsh-v1-refusals.md](nsh-v1-refusals.md)).
- No credential has been sent when a check fails.

Implemented in: `userland/nsh_attest/src/lib.rs`, `userland/nsh_client/src/client/proof.rs`.

## The host signature

Before step 1, the client verifies the host keys' signature over the
transcript:

```
SHA-512("nsh/1 host-sig\0" || TH(HOST_PROOF without its signatures))
```

Both halves must verify under the host key carried in `HOST_PROOF`. No
other check runs over parts the host keys have not been shown to sign.

Implemented in: `userland/nsh_client/src/client/proof.rs`, `userland/nsh_attest/src/evidence_verify.rs`.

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
  place, and compares it in constant time.

Implemented in: `userland/nsh_crypto/src/challenge.rs`, `userland/nsh_attest/src/steps/challenge.rs`, `userland/nsh_client/src/host_check.rs`. Vector: `userland/nsh_crypto_proofs/vectors/schedule.txt` (`challenge`).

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

Within step 5 the checks run in the order: PCR 9, PCR 8, the log and its
replay, the applications of PCR 4, the loader, the capsules of PCR 14, then the
firmware PCRs.

The step numbers are fixed. The order in which the checks run differs
between the two implementations. Either way, the first failure ends the
session with `ABORT(POLICY)`.

| Implementation | Order |
|---|---|
| `nsh_attest::check` | 1, 2, 3, 4, 5 (release, log, PCR 14, firmware PCRs), 6, 7 |
| `nsh_client` with `NonosAttester` | host signature, 1, 2, 3, 5 (release, log, PCR 14), 6, 7, the challenge read again, 4, 5 (firmware PCRs) |

> **Not settled by the code:** step 8, the device proof. The code names
> the step and its refusal (`AttestRefusal::DeviceProof`), and no checker
> implements it. Its content and the policy field that asks for it are not
> defined.

Implemented in: `userland/nsh_attest/src/check.rs`, `userland/nsh_attest/src/steps/`, `userland/nsh_attest/src/refusal_kind.rs`, `userland/nsh_attest/src/refusal_name.rs`.

### Step 1: the document

The document is read exactly as [nonosatt-v6.md](nonosatt-v6.md) lays it
out. These layout rules are part of step 1:

- Big-endian. Every length is capped. Nothing may trail.
- The whole document is at most 1 114 112 bytes.
- Flags (`registry_complete`, `iommu_enforcing`) are 0 or 1.
- `iommu_vendor` is at most 3.
- `pcr_count` is exactly 8, with indices 0, 1, 2, 4, 7, 8, 9, 14 in that order.
- `log` is 0 to 1 048 576 bytes. An empty log parses here and is refused
  in step 5 as `log`.
- `attest` is 1 to 1024 bytes. `signature` is 1 to 72 bytes.
- `ak_public` is exactly 64 bytes.
- The version is read before any field after it. A version other than 5
  is refused as `version`.

Implemented in: `userland/nsh_attest/src/doc/parse.rs`, `userland/nsh_attest/src/consts.rs`.

### Step 3: the quote

The quote is `TPMS_ATTEST` as the TPM signed it, and the
`TPMT_SIGNATURE` of the AK over it. TPM structures are big-endian.

`TPMS_ATTEST` is read to its last byte:

| Field | Size | Rule |
|---|---|---|
| `magic` | `u32` | `0xFF544347` (`TPM_GENERATED_VALUE`), else `quote` |
| `type` | `u16` | `0x8018` (`TPM_ST_ATTEST_QUOTE`), else `quote` |
| `qualifiedSigner` | `u16` size (0 to 66), bytes | |
| `extraData` | `u16` size (0 to 66), bytes | |
| `clockInfo` | `u64` clock, `u32` resetCount, `u32` restartCount, `u8` `safe` (0 or 1) | read past |
| `firmwareVersion` | `u64` | read past |
| selections | `u32` count (1 to 16), then each: `u16` hash, `u8` sizeofSelect (0 to 4), bitmap | |
| `pcrDigest` | `u16` size (0 to 66), bytes | |

Then, in order:

1. `extraData` must equal `qualifying_data(challenge, registry_root, release_set, dma)`
   recomputed by the client from the document ([nonosatt-v6.md](nonosatt-v6.md),
   "The binding"). Else `binding`.
2. `qualifiedSigner` must be a SHA-256 name: 34 bytes, the first two
   `0x000B`. Else `signer`.
3. The signature must be `TPMT_SIGNATURE` with `sigAlg` = `0x0018`
   (ECDSA) and `hash` = `0x000B` (SHA-256), then `r` and `s` each as a
   `u16` size (1 to 32) and bytes, left-padded to 32, and nothing after.
   It must verify as ECDSA P-256 over `SHA-256(TPMS_ATTEST)` under
   `ak_public` (x then y): `r` and `s` in 1 to n−1, the key on the curve.
   Else `signature`.
4. There must be exactly one selection, in the SHA-256 bank (`0x000B`),
   with bitmap `97 43 00` (PCRs 0, 1, 2, 4, 7, 8, 9, 14). Else `selection`.
5. `pcrDigest` must equal SHA-256 of the eight PCR values in the document,
   in document order. Else `pcr-digest`.

> **Not settled by the code:** `qualifiedSigner`. The code holds it to the
> shape of a SHA-256 name (34 bytes, algorithm `0x000B`). Its exact value
> is not fixed.

Implemented in: `userland/nsh_attest/src/steps/quote.rs`, `userland/nsh_attest/src/quote/`, `userland/nsh_attest/src/p256/verify.rs`.

### Step 4: the enrolment certificate

The certificate is `nsh-enrol/1` (below). The client checks:

| Check | Refusal |
|---|---|
| It parses. | `enrol` |
| `authority` names a key id the client policy holds. | `enrol-authority` |
| Both halves of `sig` verify under that key over `SHA-512("nsh/1 enrol\0" \|\| signed bytes)`. | `enrol-signature` |
| `fleet_id` is the fleet of the policy. | `enrol-fleet` |
| `host` is the host name the user typed. | `enrol-host` |
| `ak_public` is the AK of the document. | `enrol-ak` |
| `host_keys` is `H(host keys)` of `HOST_PROOF`. | `enrol-host-keys` |
| `now_ms < not_after_ms`. A certificate is refused from `now_ms >= not_after_ms`. | `enrol-expired` |
| SHA-512 of the whole certificate (signed bytes and both signatures) is not in the revoked list of the policy. | `enrol-revoked` |

- The authority and signature checks come first. Then the rest, in the
  order above.
- Host names are compared byte for byte. The client lowercases the typed
  name first.
- A record checked offline has no typed host name and no clock: `host`
  and expiry are checked online only. Revocation is checked online and
  offline.

Implemented in: `userland/nsh_attest/src/steps/enrol.rs`, `userland/nsh_client/src/enrol_check.rs`.

### Step 5: the boot chain

In [nsh-v1-attest-boot.md](nsh-v1-attest-boot.md).

### Step 6: DMA

All of these must hold, else `dma`:

- `iommu_vendor` is not 0 (an IOMMU is present);
- `iommu_enforcing` is 1;
- `unconfined_grants` is 0;
- `identity_devices` is 0.

All four values are bound into the `extraData` of the quote.

Implemented in: `userland/nsh_attest/src/steps/dma.rs`.

### Step 7: the registry

The entries come from `HOST_PROOF` ([nonosatt-v6.md](nonosatt-v6.md),
"Registry entries").

1. The entries fold to the `registry_root` of the document, and their measurements,
   that of the firmware entry aside, give its `release_set`; else `registry`.
   The root is bound by the quote.
2. `registry_complete` is 1, else `registry-complete`. The flag is not
   bound into the quote and is not the evidence: the kernel quotes only
   when its registry is complete, checked before and after the quote, and
   so always writes 1.
3. `capsule_count` equals the number of entries sent, else
   `capsule-count`. `capsule_count` is not bound into the quote; the
   entries are.
4. The authority byte of every entry is 0 (vendor), Network or not, else
   `not-vendor`. This matches the rule of step 5 that the capsules of PCR 14 are all
   kind 1.
5. Every entry holding Network (bit 2 of the capability mask) has the
   `nsh.front` measurement of the release or one in its network set,
   else `network-capsule`.
6. Exactly one entry holding Network has the `nsh.front` measurement, else
   `front`.

A record checked offline carries no entries. Step 7 then binds only the
root, through the quote ([nsh-v1-record-check.md](nsh-v1-record-check.md), "Checking a record offline").

Implemented in: `userland/nsh_attest/src/steps/registry.rs`.

`nsh-enrol/1`, the client policy, the client split of the steps and
enrolment are in [nsh-v1-enrol.md](nsh-v1-enrol.md).
