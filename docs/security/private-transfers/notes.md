# Private transfers: notes, nullifiers and the tree

[Private NOX transfers](../private-transfers.md) · the note scheme, the
relation the transfer proof enforces.

**Hash.** Poseidon2 (Grassi, Khovratovich and Schofnegger, 2023) over
Goldilocks, width 8, x^7, with the Plonky3 reference parameters, and a
distinct domain tag per use: commitment, nullifier, dummy nullifier, key,
holder tag and tree node. It commits notes, derives nullifiers and builds
the note tree inside the proof. The chain never computes it: it stores
nullifiers and roots as 32-byte words.

**Keys.** A spending secret `sk` gives `nk = H_nk(sk)` and the holder tag
`pk = H_pk(nk)`. A separate X-Wing key pair receives ciphertexts. A full
viewing key is `nk` together with that key pair.

**Note.** `(v, a, pk, rho)`: value `v` in units, asset `a` (0 for ETH,
otherwise the token address), holder tag, random blinding `rho`.
`cm = H_cm(v, a, pk, rho)`, written on chain as 32 bytes in canonical
encoding.

**Values.** Every value, fee, tip and public amount is range-checked below
2^62 in the AIR. Two inputs then sum below 2^63, below the field modulus, so
conservation in the field is conservation in the integers. Amounts are
counted in a unit fixed per pool at deployment: 10^9 base units for ETH and
NOX. A note then holds up to about 4.6 * 10^9 tokens, at a precision of one
gwei of ETH. Deposits and withdrawals are exact multiples of the unit. A
deposit that is not a multiple is refused, not rounded. The wallet offers
only multiples and shows the remainder staying public before the user signs
(`nox/vyper/docs/specification.md`, "Amounts in the shielded pool"). NOX
the supply of v2 is fixed at deployment, and its constructor refuses a supply of
`2^61 * 10^9` base units or more (`MAX_SUPPLY` in `nox/vyper/src/NoxToken.vy`).
So the whole supply is below 2^61 units, and one note can hold all of it.

**Nullifier.** `nf = H_nf(nk, cm, position)`, the leaf position included.
The nullifier of a dummy input is `H_nf_dummy(seed)` under its own tag, so it can
never equal those of a real note.
Two notes with equal commitments at different positions have different
nullifiers, so a sender who repeats a commitment cannot make the second
unspendable. Each leaf has exactly one nullifier, which only the holder of
`nk` can compute. The AIR writes every public element in canonical form.
Without that check, one nullifier would have two byte encodings and could be
spent twice.

**The relation**, which the transfer AIR enforces over the 66 public words
of the [specification](spec.md):

- 2 inputs. Each is either a note with a valid Poseidon2 path to `R_mem`, a
  holder tag matching `nk`, and its nullifier as computed; or a dummy of
  value 0 whose nullifier is `H_nf_dummy(seed)`.
- 3 outputs with their commitments: a payment output and two change
  outputs.
- Inserting the subtree `[cm0, cm1, cm2, 0]` at position `n` takes the tree
  from `R_old` to `R'`.
- At most two assets, the transfer asset and ETH. For each, the inputs plus
  any deposit equal the outputs plus any payout, plus for ETH the fee and
  the tip.
- `c` is keccak256 of the ciphertext the outputs were sealed into; the pool
  computes it, and the AIR takes it as a public word.

A NOX payment spends a NOX note and an ETH note. It creates the payment, NOX
change and ETH change after fee and tip. An ETH payment uses the third output
as a zero note. The payment ciphertext is a 1,186-byte X-Wing blob
(ML-KEM-768 with X25519; `userland/shield_core/src/notes/README.md`). Each
change output is sealed to the outgoing key of the sender with
ChaCha20-Poly1305, 96 bytes, so every record carries 1,378 bytes of
ciphertext in one layout.

**The tree.** Poseidon2, height 32, of 4-leaf subtrees, so 2^30 transfers.
The pool keeps the last 8,192 roots in a ring and computes no hash; each
transfer proves its own insert ([specification](spec.md)).

**Double spend and front-running.**

- A nullifier is accepted once: unspent, then marked, in one step; a record
  naming one nullifier twice is refused.
- The 66 words bind every field of the record, the ciphertext, the chain,
  the pool and the payee. A copied proof can only make the same transfer,
  paying the same payee.
- A transfer proved against the current root loses to any transfer that
  lands first, and reverts as "stale" before any costly step; the wallet
  re-proves against the new root.

What Lean proves about this scheme and the pool is on its own page,
[Lean](lean.md).
