# The Mesh: the key exchange, the code and sealed frames

How two machines agree a key, prove they share the same code without sending it, keep to the local link and seal their frames; part of [The Mesh: pairing two machines](mesh.md).

## The key exchange

The machine that shows the code sends an X-Wing encapsulation key; the
other answers with a ciphertext ([`src/types.rs:79`](../../../userland/tide_mesh/src/types.rs#L79 "encapsulate"), [`src/kem.rs:17`](../../../userland/nsh_crypto/src/kem.rs#L17 "X-Wing")).
Both now hold one 32-byte secret. The keys
of the pair are HKDF-SHA-512 of that secret, salted with the SHA-512 of the
two messages ([`src/keys.rs:40`](../../../userland/tide_mesh/src/keys.rs#L40 "keys"), [`src/keys.rs:45`](../../../userland/tide_mesh/src/keys.rs#L45 "hkdf512_extract")). The primitives are the ones `userland/nsh_crypto`
already carries ([`tide_mesh/Cargo.toml:23`](../../../userland/tide_mesh/Cargo.toml#L23 "nsh_crypto")).

A machine in the middle can answer each side with a key of its own. It then
holds one secret with each side, and the two sides hold different keys.
The code is what finds that out ([`src/commit.rs:32`](../../../userland/tide_mesh/src/commit.rs#L32 "commit")).

## Proving the code

The code is never sent. In each of eight rounds, one per digit
([`src/code.rs:25`](../../../userland/tide_mesh/src/code.rs#L25 "DIGITS"), [`src/commit.rs:32`](../../../userland/tide_mesh/src/commit.rs#L32 "commit")):

1. the machine that shows the code commits to its digit: an HMAC-SHA-512,
   under the commit key of the pair, of its side, the round, the digit and
   a fresh nonce ([`src/commit.rs:33`](../../../userland/tide_mesh/src/commit.rs#L33 "HmacSha512"));
2. the machine the code was typed on commits to its digit the same way;
3. the first opens its commitment by sending its nonce, and the second
   checks it against the digit its user typed;
4. only then does the second open its own, and the first checks it
   ([`src/commit.rs:47`](../../../userland/tide_mesh/src/commit.rs#L47 "proved")).

The commit key comes from the exchanged secret, so a commitment made by one
side means nothing under the keys the middle holds with the other side
([`src/keys.rs:58`](../../../userland/tide_mesh/src/keys.rs#L58 "part")). A
machine in the middle that does not know the code can do no better than
this: commit to a guess, let the showing machine open first, read the digit
of that round out of the opening, and prove that digit to the typing
machine. The showing machine then finds the guess wrong, one time in ten
aside, and ends. The middle holds one digit and has no way to the next.
[`tests/middle.rs:89`](../../../userland/tide_mesh/src/tests/middle.rs#L89 "seed") plays exactly that against sixty
pairings: none pairs, what the middle learned is always a prefix of the
code, and the typing machine goes one round past the showing machine and
no further.

So a stranger pairs with the typing machine about one time in ten million
(seven digits to guess after the one it is given) and with the showing
machine one time in a hundred million. A code is good for one attempt: any
wrong message ends the machine that heard it, and a new attempt draws a new
code ([`src/code.rs:34`](../../../userland/tide_mesh/src/code.rs#L34 "fresh")), each code as likely as any other.

The typing machine opens nothing to a machine that has not first proved
the digit of that round; a commitment sent back to its maker opens to
nothing, since the side is under the HMAC
([`tests/orders.rs:65`](../../../userland/tide_mesh/src/tests/orders.rs#L65 "a_commitment_sent_back_to_its_maker_proves_nothing")).

## The local link rule

Every packet passes a door before a byte of it is read
([`src/link.rs:59`](../../../userland/tide_mesh/src/link.rs#L59 "admit")):

- its source address must be link-local, fe80::/10 or 169.254.0.0/16,
  which no router forwards ([`src/link.rs:37`](../../../userland/tide_mesh/src/link.rs#L37 "link_local"));
- it must arrive with the hop limit it was sent with, 255, which a packet
  that crossed a router cannot have ([`src/link.rs:27`](../../../userland/tide_mesh/src/link.rs#L27 "HOPS"));
- after the first packet admitted, only that machine is admitted
  ([`tests/links.rs:42`](../../../userland/tide_mesh/src/tests/links.rs#L42 "a_door_admits_the_local_link_and_then_one_machine")).

A packet the door refuses is not read and changes nothing: a stray packet
cannot end a pairing. [`tests/links.rs:57`](../../../userland/tide_mesh/src/tests/links.rs#L57 "a_packet_from_off_the_link_is_not_read_and_ends_nothing") holds the
proofs. The rule is on what arrives; a capture of what leaves a booted
pair is row MS-5 of the release list and is not made yet
([`0.9.4/ai.md:109`](../../release/0.9.4/ai.md#L109 "MS-5")).

## Sealed frames

A frame is four length bytes, then ChaCha20-Poly1305 of a kind byte and a
body, with the length as associated data and the count of frames in that
direction as the nonce ([`src/pair.rs:19`](../../../userland/tide_mesh/src/pair.rs#L19 "ChaCha20"), [`src/pair.rs:68`](../../../userland/tide_mesh/src/pair.rs#L68 "seal")). Both sides count; the count is never sent. A frame
that does not open, or that comes out of its place, ends the direction:
nothing after it opens ([`tests/pairing.rs:37`](../../../userland/tide_mesh/src/tests/pairing.rs#L37 "a_frame_opens_once_in_its_place_and_only_on_the_other_machine"), [`tests/pairing.rs:47`](../../../userland/tide_mesh/src/tests/pairing.rs#L47 "a_changed_frame_does_not_open")).
