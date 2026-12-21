# The Mesh: what a pair does together

What a paired machine does with the other: move a thought, split a model, and keep backups; part of [The Mesh: pairing two machines](mesh.md).

## Moving a thought

`Engine::depart` of `userland/tide_engine` takes a session out of an engine
as an image ([`engine/leave.rs:31`](../../../userland/tide_engine/src/engine/leave.rs#L31 "depart")). `carry` cuts the image into sealed frames of 16 KiB and
marks the last; `Gather` on the other machine puts them together and hands
back the image for `Engine::arrive` ([`src/carry.rs:35`](../../../userland/tide_mesh/src/carry.rs#L35 "CHUNK"), [`src/carry.rs:40`](../../../userland/tide_mesh/src/carry.rs#L40 "carry"), [`src/carry.rs:64`](../../../userland/tide_mesh/src/carry.rs#L64 "Gather")). An image is at most
64 MiB ([`src/carry.rs:37`](../../../userland/tide_mesh/src/carry.rs#L37 "MOST")). A part changed, dropped, repeated or out of its place ends the
carrying ([`tests/carrying.rs:51`](../../../userland/tide_mesh/src/tests/carrying.rs#L51 "a_part_changed_dropped_or_out_of_place_ends_the_carrying")).

[`tests/mesh_move.rs:102`](../../../userland/tide_engine_proofs/src/tests/mesh_move.rs#L102 "a_thought_moved_over_the_pair_goes_on_as_if_it_had_stayed") moves a session during a ten-token request from one engine to another over a pair:
the tokens and the receipt are the ones the session makes when it stays. A
frame changed or lost on the way, or one that crossed a router, moves
nothing ([`tests/mesh_move.rs:110`](../../../userland/tide_engine_proofs/src/tests/mesh_move.rs#L110 "a_frame_changed_or_lost_on_the_way_moves_nothing")).

## A model split between the pair

A pair can run a model neither machine holds whole. The first machine
embeds the tokens and runs layers `0..at`; the hidden states cross the
pair; the second runs the rest and the logits. `Split`
([`engine/split.rs:35`](../../../userland/tide_engine/src/engine/split.rs#L35 "Split")) is a runner of the engine that does a pass this way, over
`forward_span` ([`forward/wave.rs:73`](../../../userland/tide_engine/src/forward/wave.rs#L73 "forward_span")). A layer reads and writes its
own rows of the caches and nothing of another layer, so the spans of a
pass, run in order, are the pass.

The states cross as the four bytes of each value, in sealed frames
([`src/states.rs:33`](../../../userland/tide_mesh/src/states.rs#L33 "send_states")), so the second machine goes on from the very bits the first one made
([`tests/splits.rs:48`](../../../userland/tide_mesh/src/tests/splits.rs#L48 "hidden_states_cross_as_the_bits_they_are")). [`tests/mesh_split.rs:67`](../../../userland/tide_engine_proofs/src/tests/mesh_split.rs#L67 "a_model_split_at_any_layer_makes_what_it_makes_whole") puts the split after
every layer of the test model in turn, with the states crossing a pair:
the tokens and the receipt of two requests are those of the model run in
one place. A link that fails ends the pass with an error
([`tests/mesh_split.rs:87`](../../../userland/tide_engine_proofs/src/tests/mesh_split.rs#L87 "a_link_that_fails_ends_the_pass_with_an_error")).

Where to split is chosen from what each machine measured of itself: the
time one layer takes it, and how many layers it has room for
([`src/split.rs:37`](../../../userland/tide_mesh/src/split.rs#L37 "split")). Of the splits both have room for, the
one with the shortest pass is taken, so the faster machine takes as many
layers as it holds; a model the two cannot hold between them has no split
([`tests/splits.rs:31`](../../../userland/tide_mesh/src/tests/splits.rs#L31 "the_faster_machine_takes_as_many_layers_as_it_holds"), [`tests/splits.rs:41`](../../../userland/tide_mesh/src/tests/splits.rs#L41 "a_model_the_pair_cannot_hold_has_no_split")). A machine measures both itself ([`engine/measure.rs:32`](../../../userland/tide_engine/src/engine/measure.rs#L32 "layer_ns"), [`engine/measure.rs:64`](../../../userland/tide_engine/src/engine/measure.rs#L64 "room")): `layer_ns` times a
pass of one token through every layer, the fewest of its tries over the
count of the layers, and `room` counts the layers its free bytes hold, each
at the largest layer of the model, routed experts included, with the cache
`cache_bytes` gives it ([`tests/mesh_measure.rs:61`](../../../userland/tide_engine_proofs/src/tests/mesh_measure.rs#L61 "the_room_of_a_machine_counts_the_largest_layer_and_its_cache")).

## Backups to each other

Each machine of a pair can keep backups of the other. The owner seals a
backup before it leaves ([`src/backup.rs:41`](../../../userland/tide_mesh/src/backup.rs#L41 "seal_backup")): its turn,
then a nonce, then ChaCha20-Poly1305 of the bytes under a key the peer
never holds, with the name and the turn as associated data. The nonce is
an HMAC-SHA-512 of the name, the turn and the bytes, under a second key
drawn from the owner key, so two different backups never share a nonce,
even when a machine that lost its disk counts its turns from the start
([`src/backup.rs:21`](../../../userland/tide_mesh/src/backup.rs#L21 "HMAC-SHA-512"), [`tests/backups.rs:66`](../../../userland/tide_mesh/src/tests/backups.rs#L66 "no_two_different_backups_share_a_nonce")).

The backup crosses the pair in sealed parts
([`src/lend.rs:43`](../../../userland/tide_mesh/src/lend.rs#L43 "lend")). The peer keeps it on a `Shelf` ([`src/shelf.rs:34`](../../../userland/tide_mesh/src/shelf.rs#L34 "Shelf")) under its name, a later one in place
of the one before, up to the room it was given, and answers with the
SHA-256 of what it keeps, or with nothing when it has no room. Asked for a
name, it gives the backup back, or nothing when it keeps none
([`src/shelf.rs:97`](../../../userland/tide_mesh/src/shelf.rs#L97 "sha256"), [`src/shelf.rs:52`](../../../userland/tide_mesh/src/shelf.rs#L52 "get")).

The owner opens what comes back, and refuses it if a byte was changed or
cut, if it is the backup of another name, or if it is older than the turn
the owner asks for: a peer cannot hand back an old copy as the newest
([`tests/backups.rs:44`](../../../userland/tide_mesh/src/tests/backups.rs#L44 "a_backup_changed_cut_renamed_or_older_is_refused")). [`tests/backups.rs:93`](../../../userland/tide_mesh/src/tests/backups.rs#L93 "backups_kept_by_each_other_come_back_whole") and [`tests/shelves.rs:62`](../../../userland/tide_mesh/src/tests/shelves.rs#L62 "a_shelf_keeps_no_more_than_its_room") hold the proofs: two machines
keep backups of each other from 0 bytes to more than three frames and
both come back whole, the sealed bytes hold no eight bytes of the text in
a row, and a shelf keeps no more than its room.
