# Manifests and capabilities: The binary format

Part of [Manifests and capabilities](manifests-and-capabilities.md).

## The binary format

The manifest is schema version 4
(`src/security/capsule_manifest/schema/constants.rs`,
`MANIFEST_SCHEMA_VERSION`); version 3 is the same without the IPC peer list. Multi-byte integers are big-endian. The fields, in
wire order, as `decode` reads them
([`src/security/capsule_manifest/decode/parse.rs:26-61`](../../src/security/capsule_manifest/decode/parse.rs#L26-L61 "decode"), `decode`):

| Field | Size | Rule |
|---|---|---|
| schema version | 2 bytes | 4, or 3 (no peer list) |
| certificate id | 32 bytes | BLAKE3 of the [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) |
| namespace | 1 length byte, then 1 to 96 bytes | UTF-8 |
| version | 3 × 4 bytes | major, minor, patch |
| target triple | 1 length byte, then 1 to 64 bytes | UTF-8 |
| payload hash | 32 bytes | BLAKE3 of the whole ELF |
| required caps | 8 bytes | |
| optional caps | 8 bytes | no bit may also be required |
| endpoint count | 1 byte | at most 16 |
| each endpoint | kind byte, 4-byte port, name length byte, name | kind 1 is a service, 2 a reply; name 1 to 48 bytes; no two with the same kind and name |
| peer count | 1 byte | v4 only; at most 64 |
| each peer | name length byte, name | v4 only; a service name, or `root.*` for a root and every name below it, 1 to 48 bytes of UTF-8, named once |
| signature count | 1 byte | 1 to 4 |
| each signature | algorithm byte, 16-byte key id, 2-byte length, signature | algorithm 1 is Ed25519 (64 bytes), 3 is ML-DSA-65 (3309 bytes); the length must match the algorithm |

The decoder refuses a required and optional set that overlap
(`src/security/capsule_manifest/decode/header.rs:49-53`, `OverlappingCaps`), a
duplicate endpoint (`src/security/capsule_manifest/decode/endpoints.rs:47-51`,
`DuplicateEndpoint`), and any byte after the last signature
([`src/security/capsule_manifest/decode/parse.rs:42-45`](../../src/security/capsule_manifest/decode/parse.rs#L42-L45 "TrailingBytes"), `TrailingBytes`). The
publisher signs every byte before the signature count
([`src/security/capsule_manifest/decode/parse.rs:31-42`](../../src/security/capsule_manifest/decode/parse.rs#L31-L42 "decode_with_signed_region"), `decode_with_signed_region`).
Signature sizes come from [`src/crypto/asymmetric/alg_id/lengths.rs:19-29`](../../src/crypto/asymmetric/alg_id/lengths.rs#L19-L29 "ED25519_PUBKEY_BYTES")
(`MLDSA65_SIG_BYTES`), and the algorithm byte from
[`src/crypto/asymmetric/alg_id/types.rs:39-47`](../../src/crypto/asymmetric/alg_id/types.rs#L39-L47 "from_u8") (`from_u8`). The decoder also
knows ML-DSA-44 (2) and ML-DSA-87 (4), but the policy below asks only for
Ed25519 and ML-DSA-65.

The peer list is what the capsule may send to: the route gate refuses a send
to any service outside it and logs `[CAP-DENY]`
(`src/services/registry/peers_check.rs`). A version 3 manifest carries no
list; a production kernel refuses to spawn it, and only a development kernel
(`nonos-dev-attest`) admits it, its sends then bounded by its capabilities
alone (INT-2026-001). The capsule id is derived under schema word 3 for both
versions (`verify/capsule_id.rs`), so adding the list changed no id.

The schema in `abi/capsule_manifest.schema.json` names the same fields as a JSON
object. Some of its descriptions are older than the decoder; where they differ,
the decoder is right.
