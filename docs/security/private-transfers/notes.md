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
viewing key is `nk` together with that key pair; the outgoing key derives
from `nk`, so a viewing key also finds every change note.

**Note.** `(v, a, pk, rho)`: value `v` in units, asset `a` (zero for ETH,
otherwise the token address), holder tag, random blinding `rho`.
`cm = H_cm(pk, v, a, rho)`, the asset as one element (0 for ETH, 1 for the
pool token, which the AIR derives from the public asset), written on
chain as 32 bytes in canonical encoding. The id names one token because a
pool has one: `settle` refuses any asset but zero and its fixed `TOKEN`
(tested in [`test_refusals`](../../../nox/vyper/tests/test_shield_pool.py#L98 "test_refusals")), each pool has its own tree, and the pool, the
chain and the asset words all enter the proof transcript. Every hash is a
tagged Poseidon2 sponge, lane 6 the tag and lane 7 the input length, exactly
as NON-OS/STARKs' transfer AIR computes it; the wallet hashes
([`tests/shield_notes.py`](../../../nox/vyper/tests/shield_notes.py#L16 "sponge")) are held to its vectors (`tests/vectors/shield`).

**Values.** Every value, fee, tip and public amount is range-checked below
2^61 in the AIR and the pool ([`value_ok`](../../../nox/vyper/src/shield_record.vy#L46 "value_ok")). The longest side of any balance equation has
six terms, below 6 · 2^61 = 0.75 · 2^64, under the field modulus, so
conservation in the field is conservation in the integers. Amounts are
counted in a unit fixed per pool at deployment: 10^9 base units for ETH and
NOX. A note then holds up to about 4.6 * 10^9 tokens, at a precision of one
gwei of ETH. Deposits and withdrawals are exact multiples of the unit. A
deposit that is not a multiple is refused, not rounded. The wallet offers
only multiples and shows the remainder staying public before the user signs
(`nox/vyper/docs/specification-shield.md`, "Amounts in the shielded pool"). $NOX
supply is below `2^61 * 10^9` base units, which [`nox/vyper/tools/deploy_plan.py`](../../../nox/vyper/tools/deploy_plan.py#L91 "SUPPLY_BOUND")
checks, and since the token final upgrade it can only fall.
So the whole supply is below 2^61 units, and one note can hold all of it.

**Nullifier.** `nf = H_nf(nk, cm, position)`, the leaf position included.
The nullifier of a dummy input is `H_nf_dummy(seed, 0, 0, 0, 0, 0)`, nf shape
under its own tag, so it can never equal those of a real note.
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
  value 0 whose nullifier is `H_nf_dummy(seed, 0^5)`.
- 3 outputs with their commitments: a payment output and two change
  outputs.
- Inserting the subtree `[cm0, cm1, cm2, 0]` at position `n` takes the tree
  from `R_old` to `R'`.
- At most two assets, the transfer asset A and ETH. Input 0 and outputs 0
  and 1 are in A; input 1 and output 2 are in ETH. For a token transfer,
  `v_in0 + amount_in = v_out0 + v_out1 + amount_out` and
  `v_in1 = v_out2 + fee + tip`. For an ETH transfer the two are summed into
  one, so a single ETH note can pay its own fee.
- Either input, or both, may be a dummy: a first deposit spends nothing.
- `c` is keccak256 of the ciphertext the outputs were sealed into; the pool
  computes it, and the AIR takes it as a public word.

A NOX payment spends a NOX note and an ETH note. It creates the payment, NOX
change and ETH change after fee and tip. An ETH payment uses the third output
as a zero note. The payment ciphertext is a 1,186-byte X-Wing blob
(ML-KEM-768 with X25519; `userland/shield_core/src/notes/README.md`).

**Change and the outgoing seal.** The change notes are not sealed; the
sender derives their secrets ([`tests/shield_change.py`](../../../nox/vyper/tests/shield_change.py#L8-L11 "HKDF")):

- `ovk = HKDF-SHA256(nk)`; per transfer, `HKDF-SHA256(ovk, salt nf0 || nf1
  || cm0)` gives the two change blindings.
- The seal key is `HKDF-SHA256(ovk, salt` the whole 272-byte of the record
  header`)`. The header binds every output through `cm0`, `cm1` and `cm2`
  and every public field, so a key can repeat only with the same outputs,
  that is, the same plaintext: a record made twice is the same seal, byte
  for byte.
- One 48-byte seal, ChaCha20-Poly1305 under that key with a zero nonce,
  holds the three output values. Every record carries 1,234 bytes of
  ciphertext in one layout.
- A wallet holding only `sk` scans every record, opens the seals that are
  its own, recomputes both change commitments, and so finds each change
  note, its position `4n + 1` or `4n + 2`, and its nullifier.
- Nothing the recipient holds enters the derivation: no key it can derive
  opens the seal, and no blinding it can derive confirms a guess of a
  change value.
- Two records that differ in any output or any public field have
  different seal keys, so no keystream is ever used for two plaintexts.

[`tests/test_shield_change.py`](../../../nox/vyper/tests/test_shield_change.py#L41 "test_a_sender_recovers_its_change_from_settled_records_alone") shows each point, and `tests/test_shield_fork.py`
recovers the change from the calldata of a local node alone.

**The tree.** Poseidon2, height 32, of 4-leaf subtrees, so 2^30 transfers.
The pool keeps the last 8,192 roots in a ring ([`RING`](../../../nox/vyper/src/shield_ring.vy#L18 "RING")) and computes no hash; each
transfer proves its own insert ([specification](spec.md)).

**Double spend and front-running.**

- A nullifier is accepted once: unspent, then marked, in one step; a record
  naming one nullifier twice is refused ([`spend`](../../../nox/vyper/src/shield_spend.vy#L16-L18 "spend")).
- The 66 words bind every field of the record, the ciphertext, the chain,
  the pool and the payee. A copied proof can only make the same transfer,
  paying the same payee.
- A transfer proved against the current root loses to any transfer that
  lands first, and reverts as "stale" before any costly step ([`stale`](../../../nox/vyper/src/NoxShieldPool.vy#L95 "stale")); the wallet
  re-proves against the new root.

What Lean proves about this scheme and the pool is on its own page,
[Lean](lean.md).
