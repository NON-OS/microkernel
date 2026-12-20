# The Mesh: what a pair does together

What a paired machine does with the other: move a thought, split a model, and keep backups; part of [The Mesh: pairing two machines](mesh.md).

## Moving a thought

`Engine::depart` of `userland/tide_engine` takes a session out of an engine
as an image. `carry` cuts the image into sealed frames of 16 KiB and marks
the last; `Gather` on the other machine puts them together and hands back
the image for `Engine::arrive` (`userland/tide_mesh/src/carry.rs`). An image
is at most 64 MiB. A part changed, dropped, repeated or out of its place
ends the carrying.

`userland/tide_engine_proofs/src/tests/mesh_move.rs` moves a session after
two waves of a ten-token request from one engine to another over a pair:
the tokens and the receipt are the ones the session makes when it stays. A
frame changed or lost on the way, or one that crossed a router, moves
nothing.

## A model split between the pair

A pair can run a model neither machine holds whole. The first machine
embeds the tokens and runs layers `0..at`; the hidden states cross the
pair; the second runs the rest and the logits. `Split`
(`userland/tide_engine/src/engine/split.rs`) is a runner of the engine
that does a pass this way, over `forward_span`
(`userland/tide_engine/src/forward/wave.rs`). A layer reads and writes its
own rows of the caches and nothing of another layer, so the spans of a
pass, run in order, are the pass.

The states cross as the four bytes of each value, in sealed frames
(`userland/tide_mesh/src/states.rs`), so the second machine goes on from
the very bits the first one made.
`userland/tide_engine_proofs/src/tests/mesh_split.rs` puts the split after
every layer of the test model in turn, with the states crossing a pair:
the tokens and the receipt of two requests are those of the model run in
one place. A link that fails ends the pass with an error.

Where to split is chosen from what each machine measured of itself: the
time one layer takes it, and how many layers it has room for
(`userland/tide_mesh/src/split.rs`). Of the splits both have room for, the
one with the shortest pass is taken, so the faster machine takes as many
layers as it holds; a model the two cannot hold between them has no split
(`userland/tide_mesh/src/tests/splits.rs`). A machine measures both
itself (`userland/tide_engine/src/engine/measure.rs`): `layer_ns` times a
pass of one token through every layer, the fewest of its tries over the
count of the layers, and `room` counts the layers its free bytes hold, each
at the largest layer of the model, routed experts included, with the cache
`cache_bytes` gives it (`userland/tide_engine_proofs/src/tests/mesh_measure.rs`).

## Backups to each other

Each machine of a pair can keep backups of the other. The owner seals a
backup before it leaves (`userland/tide_mesh/src/backup.rs`): its turn,
then a nonce, then ChaCha20-Poly1305 of the bytes under a key the peer
never holds, with the name and the turn as associated data. The nonce is
an HMAC-SHA-512 of the name, the turn and the bytes, under a second key
drawn from the owner key, so two different backups never share a nonce,
even when a machine that lost its disk counts its turns from the start.

The backup crosses the pair in sealed parts
(`userland/tide_mesh/src/lend.rs`). The peer keeps it on a `Shelf`
(`userland/tide_mesh/src/shelf.rs`) under its name, a later one in place
of the one before, up to the room it was given, and answers with the
SHA-256 of what it keeps, or with nothing when it has no room. Asked for a
name, it gives the backup back, or nothing when it keeps none.

The owner opens what comes back, and refuses it if a byte was changed or
cut, if it is the backup of another name, or if it is older than the turn
the owner asks for: a peer cannot hand back an old copy as the newest.
`userland/tide_mesh/src/tests/backups.rs` and
`userland/tide_mesh/src/tests/shelves.rs` hold the proofs: two machines
keep backups of each other from 0 bytes to more than three frames and
both come back whole, the sealed bytes hold no eight bytes of the text in
a row, and a shelf keeps no more than its room.
