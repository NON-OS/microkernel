# Private transfers: notes, nullifiers and the tree

[Private NOX transfers](../private-transfers.md) · the note scheme, the relation the transfer proof enforces, and what Lean proves.

**Hash.** Poseidon2 (Grassi, Khovratovich and Schofnegger, 2023) over the
transfer the field of AIR, with a 256-bit capacity and a distinct domain tag per
use. It commits notes and derives nullifiers inside the proof. The chain
never computes it: it stores commitments and nullifiers as 32-byte words.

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
Two notes with equal commitments at different positions have different
nullifiers, so a sender who repeats a commitment cannot make the second
unspendable. Each leaf has exactly one nullifier, which only the holder of
`nk` can compute. The AIR writes every public element in canonical form.
Without that check, one nullifier would have two byte encodings and could be
spent twice.

**The relation**, which the transfer AIR enforces:

- 2 inputs. Each is either a note with a valid path to `root`, an holder tag
  matching `nk`, and its nullifier as computed; or a dummy of value 0 with
  no path check and a nullifier from a random note.
- 3 outputs with their commitments: a payment output and two change
  outputs.
- At most two assets, the transfer asset and ETH. For each, the inputs equal
  the outputs plus the public withdrawal, plus for ETH the fee and the tip,
  minus any public deposit.
- `d` is keccak256 of the record exactly as the pool reads it.

A NOX payment spends a NOX note and an ETH note. It creates the payment, NOX
change and ETH change after fee and tip. An ETH payment uses the third output
as a zero note. The payment ciphertext is a 1,186-byte X-Wing blob
(ML-KEM-768 with X25519; `userland/shield_core/src/notes/README.md`). Each
change output is sealed to the outgoing key of the sender with
ChaCha20-Poly1305, 96 bytes, so every record carries 1,378 bytes of
ciphertext in one layout.

**The tree.** Keccak256, height 32, held on chain as a frontier of 30 nodes,
in the style of the Ethereum deposit contract. Each transfer inserts its
three commitments and a zero as one 4-leaf subtree, so the tree holds 2^30
transfers. A batch writes one frontier node per transfer, computes the root
once, and records it in `known[root]`. Roots never expire, so a proof made
against an older root stays valid, and concurrent transfers do not race.
Keccak costs about 36 gas per hash on chain and two paths of 32 keccak-f
permutations in the AIR. A Goldilocks Poseidon permutation measured 777,000
gas in Vyper (`kernel-profile-v2.md`).

**Double spend and front-running.**

- A nullifier is accepted once. It must be unspent and unclaimed. It is
  claimed before the proof is accepted and marked when the batch executes,
  so a batch naming one nullifier twice is refused. The prototype refuses a
  replayed transfer.
- `d` binds every byte of a record, and `D` binds the batch, chain, pool,
  gas words and payee. A copied proof can only make the same batch.

**What Lean proves.** FORMAL owns `formal/Formal/Nox/Shield*.lean`, which
builds on `verification/lean/Nonos/Stark/Pool.lean` and `NullifierSet.lean`.
Every statement is closed without placeholders or new axioms.

1. Conservation: for any witness satisfying the relation with values below
   2^62, per-asset input value equals output value plus withdrawal plus fee
   and tip minus deposit, as integers.
2. No double spend: over every trace of the operations of the pool, batches
   included, each nullifier is accepted at most once. Taking the nullifier as
   an injective function of (nk, cm, position) is a stated hypothesis, not an
   axiom. Under it, each leaf is spent at most once.
3. Solvency: over every trace, each asset the pool holds covers its unspent
   notes. The gas reserve is accounted apart from them, and a reverted
   execution moves no shielded value.
4. The frontier: the root computed after a batch equals the root of the full
   tree over the inserted leaves.

Proved so far, in `formal/Formal/Nox/Shield.lean` and `ShieldLedger.lean`,
over a state machine bound to `nox/vyper/src/NoxShieldPool.vy`, with the
hashes as parameters and their injectivity as hypotheses. A record runs by
`settle` (deposit taken, fee and tip sent to the payee) or by the ERC-4337
`execute` (no deposit, fee to the reserve, tip paid or credited), and each
payout is either paid or credited, as `shield_reserve.vy` `pay` does:

- `exec_nodup`: no nullifier is accepted twice.
- `paid_from_notes`: an executed record spends only unspent leaves of the
  tree, two different ones, and per asset pays out (withdrawal, fee, tip)
  at most their value plus its deposit.
- `pool_ledger`: over every run, per asset, the pool holds exactly the
  unspent notes, plus payouts credited but not claimed, plus for ETH the
  gas reserve, plus `burned`; and never less than zero.

`burned` exists because of a design gap the model found. A dummy input
nullifier has no path check, so a holder can name their own unspent note as
a dummy and spend its nullifier at value 0. A leaf can also be inserted at a
position its key already spent a nullifier for. Either way only the
the value of holder is lost. Deriving the nullifier of a dummy under a separate
domain tag would close the first. The frontier (item 4) is proved in `ShieldTree.lean` over any hash:
`close_root`, after fewer than 2^L inserts `close` returns the root of the
full depth-L tree over the inserted leaves padded with the zero leaf, and
`close_full`, at capacity the last insert leaves that root at level L.

Lean does not prove that the AIR implements the relation. That is held by
differential vectors between the Rust relation, the AIR and a Python model.
It does not prove the soundness of the proof layers either, which is
NON-OS/STARKs' bound, at least 100 provable bits per layer.
