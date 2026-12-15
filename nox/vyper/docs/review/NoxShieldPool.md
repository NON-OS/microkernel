# Internal review: NoxShieldPool

Independent review of the shielded pool, read against its own documents
(`docs/security/private-transfers/`, `nox/vyper/docs/threat-model.md`).
See [audit scope](../audit-scope.md) for the scope of an independent
audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Pass | the sources at `018843115` |
| Files | `NoxShieldPool.vy`, `shield_record.vy`, `shield_statement.vy`, `shield_ring.vy`, `shield_payout.vy`, `nox/vyper/tools/shield_plan.py` |
| Compiler | Vyper 0.4.3, `compiler.lock`; titanoboa on the Prague EVM |
| Specification | [shield](../specification-shield.md), `docs/security/private-transfers/spec.md` |
| Tests | `tests/test_shield_*.py`; the review ran 24 proofs of concept of its own on the real pool with a stand-in verifier, not in the tree |

## The one thing to read first

No verifier for the statement of the pool exists in this repository: no
contract for `verify(bytes,uint256[66])`, no circuit, AIR or program
image for the transfer, and no real proof of it. Every shield test runs
against a stand-in that accepts `keccak256` of the 66 public words.
`NoxV4Verifier` is not that verifier and cannot be (C-10). So "no High"
below means: no way was found to take funds from the pool given a sound
verifier of the documented relation. The pool takes on the word of the
verifier alone that the nullifiers are of real unspent notes, that
values are conserved and below 2^61, that the new root is the old root
with the three commitments inserted at the count, and that the proof is
bound to all 66 words. A verifier wrong on any of these lets a record
take every deposit (`shield_plan` accepts such a verifier today, C-4).
The pool cannot be deployed from this tree.

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change). Every finding but S1 and S9 is
open.

### S1 (Medium, fixed) An ETH credit could be impossible to claim

`pay` credits a recipient whose ETH payout fails, and `claim(to, asset)`,
the only way out, paid `to` by `send`, with less gas than the payout gave
(the payout passes 2,300 and the stipend of a call with value adds to it).
A wallet that writes storage on receive could never be paid, and the ETH
stayed in the pool. `claim` now passes `CLAIM_GAS`, 100,000, the most the
privilege check allows a payout; it clears the credit first, holds the
lock, and reverts with `"claim"` when the call fails. Test:
`test_a_credit_to_a_wallet_that_writes_on_receive_is_claimed`. A
recipient that refuses ETH outright still cannot be paid, by its own
choice.

### S2 (Medium) One settled transfer voids every proof in flight

A proof is bound to the count and the current root, since the pool
computes no hash. Of all transfers proved against one count exactly one
settles. An attacker with no funds in the pool settles an empty transfer
once per proving time and every honest transfer, withdrawals included,
reverts `"stale"`; the loser still pays the calldata floor of its proof.
`risks.md` records the race as an accident, not as an attack with this
price. Fix, a design change: insert on chain, or accept a proof against
any root of the window and insert in batches; at the least, state the
attack and require a fee per transfer.

### S3 (Medium) One transfer sent through a contract ends the documented sync

The only event holds the index and `keccak256(record)`. Wallets are told
to read each record from the calldata of the transaction. A transfer
sent through a contract leaves no commitment in calldata or logs, so a
wallet syncing as documented cannot compute that root or any later one,
and cannot spend. Any forwarder, multisig or account contract has the
same effect without malice. Fix: log the commitments, nullifiers and new
root (about 2,000 gas), or the whole record.

### S4 (Medium) The plan pins neither the verifier nor the token

`shield_plan.py` checks the code hash of the verifier against a hash
computed from the same configuration, checks the token only for length,
and does not check the chain id. A plan with a verifier that accepts
everything passes `check`, the dry run and `self_check`, and the pool it
gives pays any record. Fix: a pinned verifier code hash, the token
checks of `deploy_plan.py`, and a `self_check` that reads the pins.

### S5 (Low) The code hash of the verifier is checked once

An EIP-7702 delegated account passes the constructor with the hash of its
designator and can point at other code later. Fix: refuse code that
starts with `0xef` in the plan and the constructor.

### S6 (Low) At 2^30 transfers the pool closes with what it holds

No record can name index 2^30, so withdrawals stop too, not only
deposits. Fix: state it, or let a full pool pay out without an insert.

### S7 (Low) No measured proof fits the pool

`PROOF_MAX` is 16,384 bytes for good; the documents put the proof at 25
to 78 KB. A pool deployed as written takes no proof at all. Fix: set it
from the real proof format and hold it to a real proof in a test.

### S8 (Low) Withdrawals to addresses that can never be paid settle

A token payout to the zero address, or an ETH payout to the pool, spends
the notes and leaves a credit no claim can pay. Only the note holder can
do it to itself. Fix: refuse such counterparties.

### S9 (Low, fixed) `self_check` did not tell the verifier from the token

The two immutable words were compared as a set, so a pool deployed with
the two swapped passed. They are now compared in the order vyper lays
them out, VERIFIER then TOKEN (`test_plan_deploys_what_it_predicts`).

### S10 (Low) A token that takes a fee on transfer leaves the pool short

The deposit is a plain `transferFrom`. Known (`threat-model.md`); it
matters more with S4, since nothing checks that the token is $NOX.

### S11 (Note) NoxV4Verifier is not the verifier of the pool

The pool calls `verify(bytes,uint256[66])`; `NoxV4Verifier` has another
signature, another statement and `RELEASES_FUNDS = False`. Nothing in the
pool reads `RELEASES_FUNDS` of its verifier, so the rule that no answer
below 100 bits moves funds is enforced by no code for the pool.

### S12 (Note) What the pool leaves to the verifier

The root index is not a public word, proof bytes pass through untouched,
and the chain id enters unreduced. With a sound verifier none of these
lets a note be spent twice; the nullifiers prevent it.

### S13 (Note) Privacy statements and the record

`privacy.md` lists the asset of a transfer both as hidden and as shown;
it is shown, a header field of every record. `submitters.md` does not
say that a refused payout leaves a public credit and needs a public
claim, nor that fee and tip are public on every transfer.

### S14 (Note) A payee that cannot take 2,300 gas makes the proof useless

Fee and tip go by `send`; a payee contract that needs more makes
`settle` revert, and the transfer must be proved again.

### S15 (Note) Credits and claims log nothing

A recipient whose payout was refused has no event to find its credit.

## Checked and found sound, given a sound verifier

- Replay: a proof is refused on another chain, pool, payee, recipient,
  amount, fee, tip, asset, commitment, nullifier, root or ciphertext.
- A copied proof settles the same transfer to the same payee and
  recipient; a deposit proof serves only its depositor.
- Both nullifiers are checked and marked before the verifier call; one
  nullifier twice in a record is refused.
- The root ring overwrites exactly the root that leaves the window.
- Values below 2^61 times 10^9 stay below 2^91; `msg.value` must equal
  the ETH deposit; no rounding.
- `settle` and `claim` hold the lock and finish their writes before any
  external call; a token that calls back is refused.
- A sender cannot starve a token payout into a credit.
- No owner, no setter, no upgrade path.

## Open

- A verifier of the statement of the pool, its program image, and a real
  proof (the one thing to read first). The pool is not part of the
  thirteen contracts the mainnet package deploys.
- S2 to S4 before any deployment of a pool.

## Residual assumptions

- A sound verifier of the documented relation, at 100 provable bits.
- $NOX moves exact amounts.
