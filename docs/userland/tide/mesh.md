# The Mesh: pairing two machines

This page is for someone changing how two NØNOS machines pair and move a
thought between them. The code is in `userland/tide_mesh/src`; it does no
input or output and draws no randomness, so the same code runs in a capsule
and in its proofs.

## What a pairing is

One machine shows an eight-digit code on its console
(`userland/tide_mesh/src/shows.rs`). Its user types the code on the other
machine (`userland/tide_mesh/src/types.rs`). When the pairing ends, both
hold a `Pair` (`userland/tide_mesh/src/pair.rs`): a 32-byte name that is
the same on both, a sealing key for each direction, and a door that admits
the other machine alone.

## Parts

- [The key exchange, proving the code, the local link rule and sealed frames](mesh-pairing.md)
- [Moving a thought, a model split between the pair, and backups to each other](mesh-use.md)

## What is not here yet

- A transport: no capsule sends these messages over a NIC yet, and nothing
  has run on two booted machines.
- The console side: showing the code and reading it typed.
- For a split model: a caller that measures each machine as it pairs, a
  cache kept on each machine for its own layers (the proof runs both spans
  over one cache), and a run on two machines.
- For backups: where the owner key is kept, what is backed up and when,
  and a shelf kept on disk; the shelf is held in memory.
