# nsh/1 enrolment: nsh-enrol/1 and the client policy

This page covers the nsh-enrol/1 certificate and the policy the client holds.

## nsh-enrol/1

The enrolment certificate: the enrolment authority of the fleet states that
this TPM attestation key, these host keys, this host name, these firmware
PCRs and these boot applications belong together, until `not_after_ms`.
All integers are little-endian.

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHE` |
| version | `u16` | 1 |
| reserved | 2 | zero |
| `fleet_id` | 16 | not all zeros |
| `host` | `bytes8(1..253)` | host name shape |
| `ak_public` | 64 | the P-256 AK of the quote, x then y |
| `host_keys` | 64 | `H(host keys)`: SHA-512 of the host `HybridPublic` |
| `pcr0` | 32 | SHA-256 bank |
| `pcr1` | 32 | |
| `pcr2` | 32 | |
| `pcr7` | 32 | |
| boot apps version | `u8` | 1 |
| boot apps count | `u8` | 0 to 8 |
| boot apps | count × 32 | SHA-256 Authenticode digests, none all zeros, none twice, in the order they ran |
| `not_after_ms` | `u64` | |
| `authority` | 32 | key id of the enrolment authority |
| `sig` | `HybridSig`, 3373 | |

- The signed bytes are every field before `sig`. The authority signs
  `SHA-512("nsh/1 enrol\0" || signed bytes)` with both halves.
- The boot applications section carries its own version. A client that
  does not know a later version refuses the certificate rather than
  misreading it.
- The largest certificate is 4205 bytes.
- A revocation names a certificate by SHA-512 of all its bytes.

Implemented in: `userland/nsh_wire/src/enrol.rs`, `userland/nsh_wire/src/enrol_parse.rs`, `userland/nsh_wire/src/enrol/boot.rs`, `tools/nsh-enrol/src/encode.rs`.

## The client policy

The client holds `nsh-client-policy/1`. Once its signature has been
checked it gives:

| Item | Rule |
|---|---|
| `fleet_id` | 16 bytes, not all zeros |
| enrolment authorities | 1 to 16 hybrid public keys, none twice (by key id) |
| accepted releases | 1 to 64; each has a version, PCR 8, PCR 9, loader digest, `nsh.front` measurement and network set (0 to 32 measurements of the release network stack, each once, never the front), none all zeros; no two share a PCR 9 |
| revoked enrolments | 0 to 65 536 SHA-512 certificate digests |

A policy that could never admit a host, or could admit an unmeasured one,
is refused before use.

The signed file, its layout, its signer, its label and the order of
its checks are in [nsh-v1-client-policy.md](nsh-v1-client-policy.md).

Implemented in: `userland/nsh_attest/src/policy/`, `userland/nsh_client/src/policy.rs`.
