# nonos_memory

The record store of memory with walls
([docs/roadmap/memory.md](../../docs/roadmap/memory.md)). A memory record
carries a label, the capability that covers it, and is sealed with
ChaCha20-Poly1305 (`nonos_seal`) under a key of its own. The keys live in a
`KeyTable`, one partition per label. Forgetting a record or a label erases
the only copy of its key, and the sealed record then opens under no key that
remains.

It is a `no_std` library with no capsule, service or capability word yet.
It draws no randomness: the caller hands in 32 bytes per record key and 12
per nonce, from the TPM, and an all-zero key or nonce is refused.

## Why the record keys are random

The roadmap describes a record key derived from its label key. A derived key
can be derived again from the key it came from, so erasing it erases
nothing while the label key is kept. Each record key here is random and held
once, in the table; forgetting a record removes it and the drop overwrites
its bytes.

## The sealed record

| Bytes | Field |
|---|---|
| 8 | `NONOSMEM` |
| 1 | version, 1 |
| 3 | reserved, zero |
| 8 | label, little endian |
| 8 | record id, little endian |
| 12 | nonce |
| n | ciphertext |
| 16 | tag |

The 28 header bytes are the associated data, so a record moved to another
label or id fails its tag under every key. `open` checks length, magic,
version and the reserved bytes before any key is looked up.

## What it does not do yet

- It keeps the table in memory only: sealing the table to the machine with
  `nonos_vault`, and what a forgotten key leaves on flash, are the next units.
- It has no recall, index or grant filter (rows M-2 and M-3), and no amnesic
  login (M-5).

## Tests

14 host tests under `src/tests/`: each record opens to its own text and
header; dead entropy, a second key, a changed byte, a renamed header and a
truncated blob are refused; a forgotten record or label opens under no key
left in the table, tried on the AEAD directly, while every other record still
opens.

```sh
cd userland/nonos_memory
cargo test --release
```
