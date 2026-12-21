# nsh/1 host attestation: the quote and the enrolment certificate

This page covers step 3, the check of the TPM quote, and step 4, the check of the enrolment certificate.

### Step 3: the quote

The quote is `TPMS_ATTEST` as the TPM signed it, and the
`TPMT_SIGNATURE` of the AK over it. TPM structures are big-endian.

`TPMS_ATTEST` is read to its last byte
([`userland/nsh_attest/src/quote/attest.rs:28`](../../userland/nsh_attest/src/quote/attest.rs#L28 "parse"), [`userland/nsh_attest/src/quote/attest.rs:42`](../../userland/nsh_attest/src/quote/attest.rs#L42 "rest")):

| Field | Size | Rule |
|---|---|---|
| `magic` | `u32` | `0xFF544347` (`TPM_GENERATED_VALUE`, [`userland/nsh_attest/src/quote/mod.rs:35`](../../userland/nsh_attest/src/quote/mod.rs#L35 "TPM_GENERATED")), else `quote` |
| `type` | `u16` | `0x8018` (`TPM_ST_ATTEST_QUOTE`, [`userland/nsh_attest/src/quote/mod.rs:37`](../../userland/nsh_attest/src/quote/mod.rs#L37 "ST_ATTEST_QUOTE")), else `quote` |
| `qualifiedSigner` | `u16` size (0 to 66, [`userland/nsh_attest/src/quote/mod.rs:45`](../../userland/nsh_attest/src/quote/mod.rs#L45 "MAX_HASHED")), bytes | |
| `extraData` | `u16` size (0 to 66), bytes | |
| `clockInfo` | `u64` clock, `u32` resetCount, `u32` restartCount, `u8` `safe` (0 or 1) | read past |
| `firmwareVersion` | `u64` | read past |
| selections | `u32` count (1 to 16, [`userland/nsh_attest/src/quote/attest.rs:48`](../../userland/nsh_attest/src/quote/attest.rs#L48 "MAX_SELECTIONS")), then each: `u16` hash, `u8` sizeofSelect (0 to 4, [`userland/nsh_attest/src/quote/attest.rs:63`](../../userland/nsh_attest/src/quote/attest.rs#L63 "MAX_SELECT")), bitmap | |
| `pcrDigest` | `u16` size (0 to 66), bytes | |

Then, in order ([`userland/nsh_attest/src/quote/check.rs:33`](../../userland/nsh_attest/src/quote/check.rs#L33 "check_quote")):

1. `extraData` must equal `qualifying_data(challenge, registry_root, release_set, dma)`
   recomputed by the client from the document ([nonosatt-v6.md](nonosatt-v6.md),
   "The binding"). Else `binding`
   ([`userland/nsh_attest/src/steps/quote.rs:33`](../../userland/nsh_attest/src/steps/quote.rs#L33 "qualifying_data"), [`userland/nsh_attest/src/quote/check.rs:42`](../../userland/nsh_attest/src/quote/check.rs#L42 "extra")).
2. `qualifiedSigner` must be a SHA-256 name: 34 bytes, the first two
   `0x000B`. Else `signer` ([`userland/nsh_attest/src/quote/check.rs:45`](../../userland/nsh_attest/src/quote/check.rs#L45 "SIGNER_LEN")).
3. The signature must be `TPMT_SIGNATURE` with `sigAlg` = `0x0018`
   (ECDSA) and `hash` = `0x000B` (SHA-256), then `r` and `s` each as a
   `u16` size (1 to 32) and bytes, left-padded to 32, and nothing after
   ([`userland/nsh_attest/src/quote/sig.rs:43`](../../userland/nsh_attest/src/quote/sig.rs#L43 "TPM_ALG_ECDSA"), [`userland/nsh_attest/src/quote/sig.rs:46`](../../userland/nsh_attest/src/quote/sig.rs#L46 "padded")).
   It must verify as ECDSA P-256 over `SHA-256(TPMS_ATTEST)` under
   `ak_public` (x then y): `r` and `s` in 1 to n−1, the key on the curve
   ([`userland/nsh_attest/src/p256/verify.rs:23`](../../userland/nsh_attest/src/p256/verify.rs#L23 "verify")).
   Else `signature` ([`userland/nsh_attest/src/quote/check.rs:49`](../../userland/nsh_attest/src/quote/check.rs#L49 "sha256")).
4. There must be exactly one selection, in the SHA-256 bank (`0x000B`),
   with bitmap `97 43 00` (PCRs 0, 1, 2, 4, 7, 8, 9, 14). Else `selection`
   ([`userland/nsh_attest/src/quote/check.rs:54`](../../userland/nsh_attest/src/quote/check.rs#L54 "bitmap"), [`userland/nsh_attest/src/quote/select.rs:24`](../../userland/nsh_attest/src/quote/select.rs#L24 "bitmap")).
5. `pcrDigest` must equal SHA-256 of the eight PCR values in the document,
   in document order. Else `pcr-digest`
   ([`userland/nsh_attest/src/quote/select.rs:35`](../../userland/nsh_attest/src/quote/select.rs#L35 "pcr_digest"), [`userland/nsh_attest/src/quote/check.rs:57`](../../userland/nsh_attest/src/quote/check.rs#L57 "pcr_digest")).

> **Not settled by the code:** `qualifiedSigner`. The code holds it to the
> shape of a SHA-256 name (34 bytes, algorithm `0x000B`). Its exact value
> is not fixed.

The document-level check passes the eight PCRs and the values of the
document to the quote check
([`userland/nsh_attest/src/steps/quote.rs:34`](../../userland/nsh_attest/src/steps/quote.rs#L34 "check_quote")).

### Step 4: the enrolment certificate

The certificate is `nsh-enrol/1` ([nsh-v1-enrol-policy.md](nsh-v1-enrol-policy.md)). The client checks
([`userland/nsh_attest/src/steps/enrol.rs:29`](../../userland/nsh_attest/src/steps/enrol.rs#L29 "enrol"), [`userland/nsh_client/src/enrol_check.rs:41`](../../userland/nsh_client/src/enrol_check.rs#L41 "check")):

| Check | Refusal |
|---|---|
| It parses ([`userland/nsh_attest/src/steps/enrol.rs:35`](../../userland/nsh_attest/src/steps/enrol.rs#L35 "EnrolFormat")). | `enrol` |
| `authority` names a key id the client policy holds ([`userland/nsh_attest/src/steps/enrol.rs:36`](../../userland/nsh_attest/src/steps/enrol.rs#L36 "EnrolAuthority")). | `enrol-authority` |
| Both halves of `sig` verify under that key over `SHA-512("nsh/1 enrol\0" \|\| signed bytes)` ([`userland/nsh_crypto/src/labels.rs:47`](../../userland/nsh_crypto/src/labels.rs#L47 "Enrol"), [`userland/nsh_attest/src/steps/enrol.rs:41`](../../userland/nsh_attest/src/steps/enrol.rs#L41 "EnrolSignature")). | `enrol-signature` |
| `fleet_id` is the fleet of the policy ([`userland/nsh_attest/src/steps/enrol.rs:44`](../../userland/nsh_attest/src/steps/enrol.rs#L44 "EnrolFleet")). | `enrol-fleet` |
| `host` is the host name the user typed ([`userland/nsh_attest/src/steps/enrol.rs:45`](../../userland/nsh_attest/src/steps/enrol.rs#L45 "EnrolHost")). | `enrol-host` |
| `ak_public` is the AK of the document ([`userland/nsh_attest/src/steps/enrol.rs:46`](../../userland/nsh_attest/src/steps/enrol.rs#L46 "EnrolAk")). | `enrol-ak` |
| `host_keys` is `H(host keys)` of `HOST_PROOF` ([`userland/nsh_attest/src/steps/enrol.rs:47`](../../userland/nsh_attest/src/steps/enrol.rs#L47 "EnrolHostKeys")). | `enrol-host-keys` |
| `now_ms < not_after_ms`. A certificate is refused from `now_ms >= not_after_ms` ([`userland/nsh_client/src/enrol_check.rs:62`](../../userland/nsh_client/src/enrol_check.rs#L62 "not_after_ms")). | `enrol-expired` |
| SHA-512 of the whole certificate (signed bytes and both signatures) is not in the revoked list of the policy ([`userland/nsh_client/src/enrol_check.rs:69`](../../userland/nsh_client/src/enrol_check.rs#L69 "certificate_digest")). | `enrol-revoked` |

- The authority and signature checks come first. `nsh_attest` runs the
  rest in the order above
  ([`userland/nsh_attest/src/steps/enrol.rs:43`](../../userland/nsh_attest/src/steps/enrol.rs#L43 "checks")). The client
  runs fleet, AK, host keys and revocation, then the host name and expiry
  ([`userland/nsh_client/src/enrol_check.rs:45`](../../userland/nsh_client/src/enrol_check.rs#L45 "fleet_id")).
- Host names are compared byte for byte
  ([`userland/nsh_client/src/enrol_check.rs:51`](../../userland/nsh_client/src/enrol_check.rs#L51 "host")). The client lowercases the typed
  name first ([`userland/nsh_client/src/connect/args.rs:76`](../../userland/nsh_client/src/connect/args.rs#L76 "to_ascii_lowercase")).
- A record checked offline has no typed host name and no clock: `host`
  and expiry are checked online only
  ([`userland/nsh_client/src/enrol_check.rs:58`](../../userland/nsh_client/src/enrol_check.rs#L58 "online")). Revocation is checked online and
  offline.
