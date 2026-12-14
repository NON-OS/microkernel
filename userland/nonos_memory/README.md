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
the machine root the TPM derives (`nonos_vault`), at a generation the caller
gives; `open_table` reads it back. The plaintext is magic `NONOSMKT`, version
2, three reserved zero bytes, the record count and the generation, then 48
bytes per record: label, record id and key, in label and then record order.
`open_table` refuses any other order, a repeated record, an all-zero key or a
count that does not match the length, so one table has one encoding.

The vault alone has no rollback guard: an older copy of the sealed table
would open on the same machine and hold a forgotten key. So `open_table`
takes a floor, the value of a TPM NV counter that only counts up, and
refuses a table sealed below it as `Stale`. Forgetting runs in this order:

1. `forget` or `forget_label`, then `seal_table` at the counter plus one,
   written over the old table.
2. The counter advanced to that generation; every older copy is refused
   from here.

Stopped between the two, the new table still opens, being above the floor,
and the caller advances the counter to the generation `open_table` returns.

## What it does not do yet

- The capsule that reads and advances the TPM counter and writes the table.
- The disk scan of row M3, on a booted machine.
- Joining `Store::recall` to the kernel grant filter: recall trusts the
  `granted` labels its caller passes (`src/recall.rs`). The word index and
  `KeyTable::amnesic` are in the tree; the rows M-2 and M-3 stay as the
  release tables give them.

## Tests

48 host tests under `src/tests/`: each record opens to its own text and
header; dead entropy, a second key, a changed byte, a renamed header and a
truncated blob are refused; a forgotten record or label opens under no key
left in the table, tried on the AEAD directly, while every other record still
opens. The sealed table opens under its own root alone, holds no key in the
clear, reopens to a table that opens every record, and after a forget no
longer holds the forgotten key; every changed byte of it, and every table out
of order, repeated, with a zero key or a wrong count, is refused. A table
sealed below the counter is refused as stale, an older copy kept from before
a forget no longer opens once the counter moves, and a new table opens while
the counter is still one behind.

```sh
cd userland/nonos_memory
cargo test --release
```
