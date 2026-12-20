# nsh/1 host attestation: the quote and the enrolment certificate

This page covers step 3, the check of the TPM quote, and step 4, the check of the enrolment certificate.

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

The certificate is `nsh-enrol/1` ([nsh-v1-enrol-policy.md](nsh-v1-enrol-policy.md)). The client checks:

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
