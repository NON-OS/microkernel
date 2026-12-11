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

## The key exchange

The machine that shows the code sends an X-Wing encapsulation key; the
other answers with a ciphertext. Both now hold one 32-byte secret. The keys
of the pair are HKDF-SHA-512 of that secret, salted with the SHA-512 of the
two messages (`userland/tide_mesh/src/keys.rs`). The primitives are the
ones `userland/nsh_crypto` already carries.

A machine in the middle can answer each side with a key of its own. It then
holds one secret with each side, and the two sides hold different keys.
The code is what finds that out.

## Proving the code

The code is never sent. In each of eight rounds, one per digit
(`userland/tide_mesh/src/commit.rs`):

1. the machine that shows the code commits to its digit: an HMAC-SHA-512,
   under the commit key of the pair, of its side, the round, the digit and
   a fresh nonce;
2. the machine the code was typed on commits to its digit the same way;
3. the first opens its commitment by sending its nonce, and the second
   checks it against the digit its user typed;
4. only then does the second open its own, and the first checks it.

The commit key comes from the exchanged secret, so a commitment made by one
side means nothing under the keys the middle holds with the other side. A
machine in the middle that does not know the code can do no better than
this: commit to a guess, let the showing machine open first, read the digit
of that round out of the opening, and prove that digit to the typing
machine. The showing machine then finds the guess wrong, one time in ten
aside, and ends. The middle holds one digit and has no way to the next.
`userland/tide_mesh/src/tests/middle.rs` plays exactly that against sixty
pairings: none pairs, what the middle learned is always a prefix of the
code, and the typing machine goes one round past the showing machine and
no further.

So a stranger pairs with the typing machine about one time in ten million
(seven digits to guess after the one it is given) and with the showing
machine one time in a hundred million. A code is good for one attempt: any
wrong message ends the machine that heard it, and a new attempt draws a new
code (`userland/tide_mesh/src/code.rs`), each code as likely as any other.

The typing machine opens nothing to a machine that has not first proved
the digit of that round; a commitment sent back to its maker opens to
nothing, since the side is under the HMAC
(`userland/tide_mesh/src/tests/orders.rs`).

## The local link rule

Every packet passes a door before a byte of it is read
(`userland/tide_mesh/src/link.rs`):

- its source address must be link-local, fe80::/10 or 169.254.0.0/16,
  which no router forwards;
- it must arrive with the hop limit it was sent with, 255, which a packet
  that crossed a router cannot have;
- after the first packet admitted, only that machine is admitted.

A packet the door refuses is not read and changes nothing: a stray packet
cannot end a pairing. `userland/tide_mesh/src/tests/links.rs` holds the
proofs. The rule is on what arrives; a capture of what leaves a booted
pair is row MS-5 of the release list and is not made yet.

## Sealed frames

A frame is four length bytes, then ChaCha20-Poly1305 of a kind byte and a
body, with the length as associated data and the count of frames in that
direction as the nonce. Both sides count; the count is never sent. A frame
that does not open, or that comes out of its place, ends the direction:
nothing after it opens (`userland/tide_mesh/src/tests/pairing.rs`).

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
(`userland/tide_mesh/src/tests/splits.rs`).

## What is not here yet

- A transport: no capsule sends these messages over a NIC yet, and nothing
  has run on two booted machines.
- The console side: showing the code and reading it typed.
- For a split model: the measuring of a machine by itself, a cache kept
  on each machine for its own layers (the proof runs both spans over one
  cache), and a run on two machines.
