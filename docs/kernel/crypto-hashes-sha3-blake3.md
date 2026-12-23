# SHA-3 and BLAKE3

The Keccak sponge with its SHA-3, Keccak-256 and SHAKE instances, and the BLAKE3 tree hash, as `src/crypto/hash` implements them; part of [The kernel](README.md), next to [Kernel hash functions](crypto-hashes.md).

## The Keccak permutation

`keccak_f` runs the permutation over 25 lanes of 64 bits: per round theta, rho with pi, chi, then the round constant XORed into lane 0, for as many rounds as `ROUND_CONSTANTS` has entries ([`src/crypto/hash/sha3/keccak.rs:25-34`](../../src/crypto/hash/sha3/keccak.rs#L25-L34 "keccak_f")). That table has 24 entries, so the permutation is Keccak-f[1600] with 24 rounds ([`src/crypto/hash/sha3/constants.rs:17`](../../src/crypto/hash/sha3/constants.rs#L17 "ROUND_CONSTANTS")). The 24 rotation offsets and the lane order of pi are tables too ([`src/crypto/hash/sha3/constants.rs:44-48`](../../src/crypto/hash/sha3/constants.rs#L44-L48 "PI_LANE")).

| Step | What it does | Where |
|---|---|---|
| theta | XORs each lane with the parity of the column to its left and the rotated parity of the column to its right | [`src/crypto/hash/sha3/round.rs:22-35`](../../src/crypto/hash/sha3/round.rs#L22-L35 "theta") |
| rho, pi | moves 24 lanes along the pi order, rotating each by its offset | [`src/crypto/hash/sha3/round.rs:37-52`](../../src/crypto/hash/sha3/round.rs#L37-L52 "rho_pi") |
| chi | XORs each lane with the AND of the inverted next lane and the lane after it, in its row | [`src/crypto/hash/sha3/round.rs:54-63`](../../src/crypto/hash/sha3/round.rs#L54-L63 "chi") |

## The sponge

`Keccak::new` takes a capacity in bits, an output length in bytes and a domain suffix byte. It asserts that the capacity is at most 1600 bits and a multiple of 8, and sets the rate to `(1600 - capacity) / 8` bytes ([`src/crypto/hash/sha3/keccak.rs:44-56`](../../src/crypto/hash/sha3/keccak.rs#L44-L56 "rate")). `update` only appends to a heap buffer ([`src/crypto/hash/sha3/keccak.rs:58-60`](../../src/crypto/hash/sha3/keccak.rs#L58-L60 "extend_from_slice")); the work happens in `finalize`.

Absorbing appends the suffix byte, pads with zeros to a multiple of the rate, sets the top bit of the last byte, and XORs each rate-sized block into the lanes little-endian before a permutation ([`src/crypto/hash/sha3/keccak.rs:62-83`](../../src/crypto/hash/sha3/keccak.rs#L62-L83 "absorb")). Squeezing reads up to one rate of bytes from the lanes and permutes again only while more output is wanted ([`src/crypto/hash/sha3/keccak.rs:85-107`](../../src/crypto/hash/sha3/keccak.rs#L85-L107 "squeeze")). On drop the lanes and the buffer are cleared with volatile writes ([`src/crypto/hash/sha3/keccak.rs:115-120`](../../src/crypto/hash/sha3/keccak.rs#L115-L120 "volatile_fill")).

| Type | Capacity | Rate | Output | Suffix | Where |
|---|---|---|---|---|---|
| `Sha3_256` | 512 bits | 136 bytes | 32 bytes | `0x06` | [`src/crypto/hash/sha3/sha3_256.rs:28`](../../src/crypto/hash/sha3/sha3_256.rs#L28 "Keccak::new") |
| `Sha3_512` | 1024 bits | 72 bytes | 64 bytes | `0x06` | [`src/crypto/hash/sha3/sha3_512.rs:28`](../../src/crypto/hash/sha3/sha3_512.rs#L28 "Keccak::new") |
| `Keccak256` | 512 bits | 136 bytes | 32 bytes | `0x01` | [`src/crypto/hash/sha3/keccak256.rs:28`](../../src/crypto/hash/sha3/keccak256.rs#L28 "Keccak::new") |
| `Shake128` | 256 bits | 168 bytes | chosen at `finalize` | `0x1f` | [`src/crypto/hash/sha3/shake.rs:32`](../../src/crypto/hash/sha3/shake.rs#L32 "Keccak::new") |
| `Shake256` | 512 bits | 136 bytes | chosen at `finalize` | `0x1f` | [`src/crypto/hash/sha3/shake.rs:63`](../../src/crypto/hash/sha3/shake.rs#L63 "Keccak::new") |

`Keccak256` is the original Keccak padding, suffix `0x01`, not SHA3-256. A SHAKE output length is written into the sponge just before it finalizes, and the result is a heap vector of that many bytes ([`src/crypto/hash/sha3/shake.rs:39-42`](../../src/crypto/hash/sha3/shake.rs#L39-L42 "output_len")). Each type but `Shake128` also has a one-shot function: `sha3_256`, `sha3_512`, `keccak256` and `shake256` ([`src/crypto/hash/sha3/mod.rs:25-29`](../../src/crypto/hash/sha3/mod.rs#L25-L29 "shake256")).

## BLAKE3 parameters

| Constant | Value | Where |
|---|---|---|
| `OUT_LEN`, `KEY_LEN` | 32 bytes each | [`src/crypto/hash/blake3/constants.rs:17-18`](../../src/crypto/hash/blake3/constants.rs#L17-L18 "KEY_LEN") |
| `BLOCK_LEN` | 64 bytes | [`src/crypto/hash/blake3/constants.rs:24`](../../src/crypto/hash/blake3/constants.rs#L24 "BLOCK_LEN") |
| `CHUNK_LEN` | 1024 bytes | [`src/crypto/hash/blake3/constants.rs:25`](../../src/crypto/hash/blake3/constants.rs#L25 "CHUNK_LEN") |
| `MAX_DEPTH` | 54 chaining values on the stack | [`src/crypto/hash/blake3/constants.rs:26`](../../src/crypto/hash/blake3/constants.rs#L26 "MAX_DEPTH") |
| domain flags | bits 0 to 6: chunk start, chunk end, parent, root, keyed, derive-key context, derive-key material | [`src/crypto/hash/blake3/constants.rs:28-34`](../../src/crypto/hash/blake3/constants.rs#L28-L34 "DERIVE_KEY_MATERIAL") |

## BLAKE3 compression and chunks

`g` mixes four state words with two message words using rotations of 16, 12, 8 and 7 bits ([`src/crypto/hash/blake3/compress.rs:20-29`](../../src/crypto/hash/blake3/compress.rs#L20-L29 "rotate_right")). A round applies `g` to the four columns, then the four diagonals ([`src/crypto/hash/blake3/compress.rs:37-47`](../../src/crypto/hash/blake3/compress.rs#L37-L47 "round")). `compress` starts from the chaining value, four IV words, the 64-bit counter, the block length and the flags, runs seven rounds with `MSG_PERMUTATION` applied between them, and XORs the halves together and the chaining value into the upper half ([`src/crypto/hash/blake3/compress.rs:58-104`](../../src/crypto/hash/blake3/compress.rs#L58-L104 "compress"), [`src/crypto/hash/blake3/constants.rs:37`](../../src/crypto/hash/blake3/constants.rs#L37 "MSG_PERMUTATION")). Every index is a constant so the state stays in registers, as the comment before `round` records ([`src/crypto/hash/blake3/compress.rs:31-36`](../../src/crypto/hash/blake3/compress.rs#L31-L36 "registers")).

A `ChunkState` compresses a buffered block only when more input arrives, so the last block of a chunk is always kept for its output, which carries the chunk-end flag; the first block carries the chunk-start flag ([`src/crypto/hash/blake3/chunk.rs:47-93`](../../src/crypto/hash/blake3/chunk.rs#L47-L93 "CHUNK_END")).

## The BLAKE3 tree

`Hasher` has three modes. `new` keys with the IV. `new_keyed` keys with a 32-byte key and the keyed flag. `new_derive_key` first hashes the context string with the context flag, then keys with that digest and the material flag ([`src/crypto/hash/blake3/hasher.rs:35-52`](../../src/crypto/hash/blake3/hasher.rs#L35-L52 "new_derive_key")).

`update` cuts the input into 1024-byte chunks. When a chunk is full and more input arrives, its chaining value is pushed and a chunk with the next counter starts ([`src/crypto/hash/blake3/hasher.rs:84-102`](../../src/crypto/hash/blake3/hasher.rs#L84-L102 "push_cv")). `push_cv` merges one stack entry per trailing 1 bit of the chunk counter into a parent node before it pushes, which keeps the stack the left edge of the tree ([`src/crypto/hash/blake3/hasher.rs:65-82`](../../src/crypto/hash/blake3/hasher.rs#L65-L82 "total_chunks")). A parent node compresses the two child chaining values as one block under the key words with the parent flag ([`src/crypto/hash/blake3/output.rs:125-135`](../../src/crypto/hash/blake3/output.rs#L125-L135 "parent_output")).

`finalize` folds the stack from the top into the last chunk output ([`src/crypto/hash/blake3/hasher.rs:104-119`](../../src/crypto/hash/blake3/hasher.rs#L104-L119 "final_output")). `finalize_xof` returns an `OutputReader`, which adds the root flag and compresses the root node once per 64-byte block of output with a rising counter ([`src/crypto/hash/blake3/output.rs:31-70`](../../src/crypto/hash/blake3/output.rs#L31-L70 "fill")). The one-shot helpers are `blake3_hash`, `blake3_hash_xof`, `blake3_keyed_hash` and `blake3_derive_key` ([`src/crypto/hash/blake3/api.rs:23-45`](../../src/crypto/hash/blake3/api.rs#L23-L45 "blake3_derive_key")).

## Clearing state

`Output` has no `Copy`, so each copy of a chaining value is dropped and cleared ([`src/crypto/hash/blake3/output.rs:88-104`](../../src/crypto/hash/blake3/output.rs#L88-L104 "Copy")). `ChunkState` and `OutputReader` clear their buffers on drop ([`src/crypto/hash/blake3/chunk.rs:96-102`](../../src/crypto/hash/blake3/chunk.rs#L96-L102 "secure_zero"), [`src/crypto/hash/blake3/output.rs:79-86`](../../src/crypto/hash/blake3/output.rs#L79-L86 "secure_zero")). `Hasher` clears its key words and every stack entry below its high-water mark, `cv_stack_high`, on drop ([`src/crypto/hash/blake3/hasher.rs:138-153`](../../src/crypto/hash/blake3/hasher.rs#L138-L153 "cv_stack_high")).

## Limits and failure

The BLAKE3 functions and the SHA-3 functions return no error. `Keccak::new` panics through `assert!` on a capacity over 1600 bits or not a multiple of 8, and every caller in the tree passes a constant from the table above ([`src/crypto/hash/sha3/keccak.rs:46-47`](../../src/crypto/hash/sha3/keccak.rs#L46-L47 "assert")). The sponge keeps the whole input on the heap until `finalize`, while BLAKE3 holds one chunk and a stack of `MAX_DEPTH` chaining values of 8 words each ([`src/crypto/hash/blake3/hasher.rs:24-32`](../../src/crypto/hash/blake3/hasher.rs#L24-L32 "cv_stack")).

## Tests

`crypto_proofs` mounts `sha3/mod.rs` and `blake3/mod.rs` as shipped ([`userland/crypto_proofs/src/hash/mod.rs:52-64`](../../userland/crypto_proofs/src/hash/mod.rs#L52-L64 "path")).

| File | What it checks | Where |
|---|---|---|
| `sha3_tests.rs` | SHA3-256 and SHA3-512 against FIPS 202 vectors | [`userland/crypto_proofs/src/sha3_tests.rs:20`](../../userland/crypto_proofs/src/sha3_tests.rs#L20 "FIPS 202") |
| `keccak_kat_tests.rs` | Keccak-f[1600] of the zero state once and twice, SHA3-256 and Keccak-256 of published messages | [`userland/crypto_proofs/src/keccak_kat_tests.rs:17-22`](../../userland/crypto_proofs/src/keccak_kat_tests.rs#L17-L22 "intermediate") |
| `blake3_tests.rs` | the BLAKE3 team vectors from `test_vectors.json`, plain, keyed and derive-key | [`userland/crypto_proofs/src/blake3_tests.rs:23`](../../userland/crypto_proofs/src/blake3_tests.rs#L23 "test_vectors.json") |
| `blake3_ref_tests.rs` | every mode against the reference crate, at every length through four chunks and fed in uneven pieces | [`userland/crypto_proofs/src/blake3_ref_tests.rs:17-21`](../../userland/crypto_proofs/src/blake3_ref_tests.rs#L17-L21 "reference crate") |

`kernel_proofs` mounts `blake3/mod.rs` for the capability token ([`userland/kernel_proofs/src/crypto/mod.rs:27`](../../userland/kernel_proofs/src/crypto/mod.rs#L27 "blake3")), and `stark_proofs` mounts both modules for its verifier ([`userland/stark_proofs/src/crypto/hash/mod.rs:8-15`](../../userland/stark_proofs/src/crypto/hash/mod.rs#L8-L15 "keccak256")).
