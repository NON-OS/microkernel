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

## The sealed key table

`seal_table` writes the whole table as one vault record, `memory.keys`, under
the machine root the TPM derives (`nonos_vault`), and `open_table` reads it
back. The plaintext is magic `NONOSMKT`, version 1, three reserved zero
bytes and the record count, then 48 bytes per record: label, record id and
key, in label and then record order. `open_table` refuses any other order, a
repeated record, an all-zero key or a count that does not match the length,
so one table has one encoding.

Forgetting is a `forget` or `forget_label` followed by a new `seal_table`
written over the old one. The vault has no rollback guard: a copy of an
older sealed table still opens on the same machine and still holds the
forgotten key. A forgotten key is gone once every older copy of the table is
overwritten.

## What it does not do yet

- A TPM counter that makes every older sealed table refuse to open, so a
  copy kept elsewhere cannot bring a forgotten key back.
- The disk scan of row M3, on a booted machine.
- Recall, the index and the grant filter (rows M-2 and M-3), and the amnesic
  login (M-5).

## Tests

25 host tests under `src/tests/`: each record opens to its own text and
header; dead entropy, a second key, a changed byte, a renamed header and a
truncated blob are refused; a forgotten record or label opens under no key
left in the table, tried on the AEAD directly, while every other record still
opens. The sealed table opens under its own root alone, holds no key in the
clear, reopens to a table that opens every record, and after a forget no
longer holds the forgotten key; every changed byte of it, and every table out
of order, repeated, with a zero key or a wrong count, is refused.

```sh
cd userland/nonos_memory
cargo test --release
```
