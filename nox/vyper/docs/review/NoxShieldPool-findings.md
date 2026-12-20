# Internal review of NoxShieldPool: findings S1 to S10

This page holds the severity scale and findings S1 to S10.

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

No record can name index 2^30, so deposits and
withdrawals both stop. Fix: state it, or let a full pool pay out without an insert.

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
