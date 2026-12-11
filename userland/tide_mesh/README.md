# tide_mesh

The pairing of two machines on one local link, and a thought moved between
them ([docs/userland/tide/mesh.md](../../docs/userland/tide/mesh.md)).

One machine shows an eight-digit code, its user types it on the other. The
two exchange an X-Wing key and prove the code to each other one digit a
round under a key only the two ends of that exchange hold. What comes out
is a `Pair`: a name, a sealed frame each way, and a door that admits the
other machine alone. `carry` and `Gather` move the image of an engine
session over the pair.

It is a `no_std` library. It does no input or output and draws no
randomness: the caller moves the bytes, says how each packet arrived (its
source address and hop limit), and hands in fresh random bytes for each
attempt. No capsule uses it yet.

```sh
cargo test                      # 28 proofs
```

`split` chooses where to split a model between the two machines from what
each measured of itself, and `send_states` carries the hidden states of a
pass across.

The move of a session between two engines over a pair is proved in
`userland/tide_engine_proofs/src/tests/mesh_move.rs`, and a model split
between the pair in `userland/tide_engine_proofs/src/tests/mesh_split.rs`.
