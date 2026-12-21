# nsh/1 enrolment: nsh-enrol/1 and the client policy

This page covers the nsh-enrol/1 certificate and the policy the client holds.

## nsh-enrol/1

The enrolment certificate: the enrolment authority of the fleet states that
this TPM attestation key, these host keys, this host name, these firmware
PCRs and these boot applications belong together, until `not_after_ms`
([`userland/nsh_wire/src/enrol.rs:37`](../../userland/nsh_wire/src/enrol.rs#L37 "Enrol")). All integers are little-endian
([`userland/nsh_wire/src/reader.rs:58`](../../userland/nsh_wire/src/reader.rs#L58 "from_le_bytes")). The reader places
every field in this order ([`userland/nsh_wire/src/enrol_parse.rs:27`](../../userland/nsh_wire/src/enrol_parse.rs#L27 "parse")).

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHE` ([`userland/nsh_wire/src/enrol.rs:27`](../../userland/nsh_wire/src/enrol.rs#L27 "ENROL_MAGIC")) |
| version | `u16` | 1 ([`userland/nsh_wire/src/enrol.rs:28`](../../userland/nsh_wire/src/enrol.rs#L28 "ENROL_VERSION")) |
| reserved | 2 | zero |
| `fleet_id` | 16 | not all zeros ([`userland/nsh_wire/src/enrol.rs:53`](../../userland/nsh_wire/src/enrol.rs#L53 "fleet")) |
| `host` | `bytes8(1..253)` | host name shape ([`userland/nsh_wire/src/enrol_parse.rs:32`](../../userland/nsh_wire/src/enrol_parse.rs#L32 "names")) |
| `ak_public` | 64 | the P-256 AK of the quote, x then y |
| `host_keys` | 64 | `H(host keys)`: SHA-512 of the host `HybridPublic` ([`userland/nsh_crypto/src/challenge.rs:33`](../../userland/nsh_crypto/src/challenge.rs#L33 "key_digest")) |
| `pcr0` | 32 | SHA-256 bank |
| `pcr1` | 32 | |
| `pcr2` | 32 | |
| `pcr7` | 32 | |
| boot apps version | `u8` | 1 ([`userland/nsh_wire/src/enrol/boot.rs:27`](../../userland/nsh_wire/src/enrol/boot.rs#L27 "BOOT_APPS_VERSION")) |
| boot apps count | `u8` | 0 to 8 ([`userland/nsh_wire/src/enrol/boot.rs:29`](../../userland/nsh_wire/src/enrol/boot.rs#L29 "MAX_BOOT_APPS")) |
| boot apps | count × 32 | SHA-256 Authenticode digests, none all zeros, none twice, in the order they were enrolled ([`userland/nsh_wire/src/enrol/boot.rs:46`](../../userland/nsh_wire/src/enrol/boot.rs#L46 "again")) |
| `not_after_ms` | `u64` | |
| `authority` | 32 | key id of the enrolment authority |
| `sig` | `HybridSig`, 3373 | |

- The signed bytes are every field before `sig`
  ([`userland/nsh_wire/src/keys.rs:69`](../../userland/nsh_wire/src/keys.rs#L69 "before_sig")). The authority signs
  `SHA-512("nsh/1 enrol\0" || signed bytes)` with both halves
  ([`userland/nsh_attest/src/steps/enrol.rs:37`](../../userland/nsh_attest/src/steps/enrol.rs#L37 "labelled")).
- The boot applications section carries its own version. A client that
  does not know a later version refuses the certificate rather than
  misreading it ([`userland/nsh_wire/src/enrol/boot.rs:35`](../../userland/nsh_wire/src/enrol/boot.rs#L35 "BOOT_APPS_VERSION")).
- The largest certificate is 4205 bytes ([`userland/nsh_wire/src/host_proof.rs:27`](../../userland/nsh_wire/src/host_proof.rs#L27 "MAX_ENROL")).
- A revocation names a certificate by SHA-512 of all its bytes
  ([`userland/nsh_attest/src/steps/enrol.rs:49`](../../userland/nsh_attest/src/steps/enrol.rs#L49 "sha512")).
- The registrar tool writes the same layout ([`tools/nsh-enrol/src/encode.rs:35`](../../tools/nsh-enrol/src/encode.rs#L35 "body")).

## The client policy

The client holds `nsh-client-policy/1`. Once its signature has been
checked it gives ([`userland/nsh_attest/src/policy/build.rs:43`](../../userland/nsh_attest/src/policy/build.rs#L43 "new")):

| Item | Rule |
|---|---|
| `fleet_id` | 16 bytes, not all zeros ([`userland/nsh_attest/src/policy/build.rs:51`](../../userland/nsh_attest/src/policy/build.rs#L51 "Fleet")) |
| enrolment authorities | 1 to 16 hybrid public keys, none twice (by key id) ([`userland/nsh_attest/src/policy/build.rs:56`](../../userland/nsh_attest/src/policy/build.rs#L56 "Authorities")) |
| accepted releases | 1 to 64; each has a version, PCR 8, PCR 9, loader digest, `nsh.front` measurement and network set (0 to 32 measurements of the release network stack, each once, never the front, [`userland/nsh_attest/src/policy/network.rs:24`](../../userland/nsh_attest/src/policy/network.rs#L24 "network")), none all zeros; no two share a PCR 9 ([`userland/nsh_attest/src/policy/build.rs:63`](../../userland/nsh_attest/src/policy/build.rs#L63 "ZeroValue"), [`userland/nsh_attest/src/policy/build.rs:67`](../../userland/nsh_attest/src/policy/build.rs#L67 "SharedPcr9")) |
| revoked enrolments | 0 to 65 536 SHA-512 certificate digests ([`userland/nsh_attest/src/policy/build.rs:70`](../../userland/nsh_attest/src/policy/build.rs#L70 "MAX_REVOKED")) |

A policy that could never admit a host, or could admit an unmeasured one,
is refused before use. The client keeps the fleet, the authority keys and
the revoked digests for step 4 ([`userland/nsh_client/src/policy.rs:55`](../../userland/nsh_client/src/policy.rs#L55 "Policy")).

The signed file, its layout, its signer, its label and the order of
its checks are in [nsh-v1-client-policy.md](nsh-v1-client-policy.md).
