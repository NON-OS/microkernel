# blockfs_decode_proofs

Host proofs for the BlockFS superblock and node decoders, the code that reads disk bytes into a mount ([`deserialize.rs:25`](../../src/fs/blockfs/deserialize.rs#L25 "deserialize"), [`src/fs/blockfs/deserialize_node.rs:28`](../../src/fs/blockfs/deserialize_node.rs#L28 "deserialize_node")). Their encoders, constants and byte helpers are mounted by `#[path]` as shipped ([`mod.rs:20`](src/fs/blockfs/mod.rs#L20 "constants.rs")). Two parts are stand-ins: the error type, with the one variant the decoders return ([`error.rs:23`](src/fs/blockfs/error.rs#L23 "InvalidSuperblock")), and the hash the mounted digest calls ([`digest.rs:19`](../../src/fs/blockfs/digest.rs#L19 "digest")), which here is the BLAKE3 of the `blake3` crate ([`hash.rs:21`](src/crypto/hash.rs#L21 "blake3_hash")). The same checks run as the fuzz targets of [`fuzz`](fuzz/README.md) ([`check.rs:31`](src/check.rs#L31 "superblock"), [`check.rs:39`](src/check.rs#L39 "node")); no other crate depends on it.

## What it proves

| Property | Superblock | Node |
|---|---|---|
| A record the encoder wrote reads back, with its digest | [`superblock.rs:43`](src/tests/superblock.rs#L43 "a_written_superblock_reads_back_with_its_digest") | [`node.rs:46`](src/tests/node.rs#L46 "a_written_node_reads_back_with_its_digest") |
| Every prefix shorter than the record is refused | [`superblock.rs:53`](src/tests/superblock.rs#L53 "every_short_block_is_refused") | [`node.rs:54`](src/tests/node.rs#L54 "every_short_node_is_refused") |
| A change to any byte of the record is refused | [`superblock.rs:61`](src/tests/superblock.rs#L61 "every_changed_byte_the_digest_covers_is_refused") | [`node.rs:62`](src/tests/node.rs#L62 "every_changed_byte_the_digest_covers_is_refused") |
| Bytes after the record in the block are not read | [`superblock.rs:71`](src/tests/superblock.rs#L71 "bytes_past_the_superblock_are_not_read") | [`node.rs:72`](src/tests/node.rs#L72 "bytes_past_the_node_are_not_read") |
| Another magic or version is refused with a digest that matches it | [`superblock.rs:79`](src/tests/superblock.rs#L79 "another_magic_or_version_is_refused_with_a_matching_digest") | [`node.rs:80`](src/tests/node.rs#L80 "another_magic_or_version_is_refused_with_a_matching_digest") |
| Random bytes of every length up to two blocks are refused, with no panic | [`superblock.rs:91`](src/tests/superblock.rs#L91 "random_bytes_of_any_length_are_refused_without_a_panic") | [`node.rs:92`](src/tests/node.rs#L92 "random_bytes_of_any_length_are_refused_without_a_panic") |
| A record that decodes is the one its encoder writes back, byte for byte | [`superblock.rs:102`](src/tests/superblock.rs#L102 "a_decoded_record_is_the_one_its_encoder_writes") | [`node.rs:103`](src/tests/node.rs#L103 "a_decoded_record_is_the_one_its_encoder_writes") |
| A byte no field holds is refused unless it is zero, with a digest that matches it | — | [`node.rs:114`](src/tests/node.rs#L114 "bytes_no_field_holds_are_refused_unless_zero") |

The layout the decoders rely on is held beside them: each record fits a plain block with its digest last ([`layout.rs:30`](src/tests/layout.rs#L30 "each_record_fits_a_plain_block_with_its_digest_last")), nothing is allocated inside the header ring ([`layout.rs:37`](src/tests/layout.rs#L37 "nothing_is_allocated_inside_the_header_ring")), the mode type bits stay apart from the permission bits ([`layout.rs:42`](src/tests/layout.rs#L42 "the_type_bits_are_apart_from_each_other_and_the_permissions")), and a sealed sector names its own format ([`layout.rs:48`](src/tests/layout.rs#L48 "a_sealed_sector_names_its_own_format")).

## Limits

- The hash is the `blake3` crate, not the kernel implementation; the decoders are held against their own encoders, so these tests say nothing about the kernel BLAKE3.
- Random bytes in the tests come from a seeded generator, the same on every run; the fuzz targets search wider, but cannot forge a digest, so what they reach past the checks is what the tests already hold.
- The directory blocks and the tree are held in `fs_proofs`, not here; the sealed sector layer under BlockFS is not mounted.

## Run it

```sh
cargo test --manifest-path userland/blockfs_decode_proofs/Cargo.toml
cargo clippy --manifest-path userland/blockfs_decode_proofs/Cargo.toml --all-targets -- -D warnings
```
