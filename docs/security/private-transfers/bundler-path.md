# Private transfers: the bundler path

[Private NOX transfers](../private-transfers.md) · the pool as its own ERC-4337 account, its reserve, and the execution floor.

Whoever sends an Ethereum transaction pays from an account, and that account
is public. Three paths reach the pool: this one, and the two in
[aggregation and direct submission](other-paths.md). None needs a party the
user must trust, and the user can always use the third, direct submission,
alone.

## 1. The pool as its own ERC-4337 account

The pool implements the ERC-4337 account interface for the canonical
EntryPoint v0.8. A batch is one UserOperation: `sender` is the pool, `callData`
carries the records and the payee, and `signature` carries the proof. Any
public bundler can include it and is paid by the EntryPoint from the pool
deposit. ERC-7562 forbids one address from being both a paymaster and a
sender (STO-040), so the pool pays as the sender, which is the role the
paymaster would otherwise fill. It stakes the EntryPoint amount bundlers
require (`MIN_STAKE_VALUE`, unstake delay at least one day) at construction.
No function unlocks the stake.

`validateUserOp`:

1. refuses any caller but the EntryPoint fixed at deployment;
2. requires the nonce key to be the top 192 bits of the first nullifier;
3. requires `callGasLimit` to be at least 200,000 plus 175,000 per transfer,
   the floor derived below, so execution cannot run out of gas;
4. requires the fees of the batch to cover the gas limits at `maxFeePerGas`;
5. checks every root is known, every nullifier is unspent and not already
   claimed in this transaction, and claims each in transient storage
   (EIP-1153), so a second operation in the same bundle spending the same
   note fails validation;
6. verifies the proof against `D`, with the gas words bound in `gasbind`;
7. pays the EntryPoint what it is missing, from the gas reserve, and
   lowers the reserve by that amount.

Validation writes no persistent storage other than the reserve. It does not
mark nullifiers, insert outputs or move shielded value; its claims live in
transient storage and end with the transaction. Execution marks the
nullifiers spent, inserts the outputs, records the root, logs the records,
moves the fees of the batch from shielded value into the reserve, and makes the
payouts. A payout gets bounded gas (2,300 for ETH, a fixed limit for the
token); one that fails is credited to the recipient, so no recipient can make
execution revert.

**Why the gas words are in the proof.** Nothing signs a UserOperation; the
proof is its only authorisation. A bundler could otherwise lower
`callGasLimit` so that execution fails after the fee was taken. The prototype
refuses an operation whose gas word changed after proving.

**The invariant: the execution of a validated operation cannot fail.** This
matters because validation consumes the nonce of the operation, key `nf0` at
sequence 0. If execution then failed, the notes would keep their value, but
the first note could never again lead a UserOperation. It would stay
spendable directly or in another position of a batch. Letting it retry at a
later sequence would instead let one proof replay and draw a prefund from the
reserve each time. So execution is made unable to fail:

- Every way execution can spend gas is bounded:
  - two nullifier writes, one frontier insertion, one log of the record and
    one payout per transfer;
  - one root per batch;
  - a payout forwards at most 2,300 gas for ETH and 60,000 for the token.
    An ERC-20 transfer to a new holder measured 23,207. A payout that fails
    is credited to the recipient, at most one more storage write.
- The floor comes from the worst cases measured over every combination of:
  - tree states that make insertion walk the full frontier, or the root read
    all 30 nodes;
  - ETH payouts that create accounts;
  - a token that burns its whole 60,000 and fails.

  Worst execution of `NoxShieldPool` measured 337,954 at N = 1, 487,519 at
  N = 2, 637,946 at N = 3, 788,171 at N = 4, 1,393,967 at N = 8, 2,621,931
  at N = 16 and 5,141,771 at N = 32. The floor, 200,000 + 175,000 N, is at
  least 10% above each. The test fails if a change ever narrows that margin.
- `nox/vyper/tests/test_shield_floor.py` runs those worst cases on
  `NoxShieldPool` through the real EntryPoint, with `callGasLimit` exactly
  at the floor, for N = 1, 2, 3, 8 and 32. Every batch executes: all
  nullifiers are spent and every output is inserted. One gas below the floor
  is refused at validation.

The assets of the pool are fixed at deployment (ETH and NOX), so the token bound
is a margin, not a defence against an unknown token. A future fork that
reprices storage or calls by more than the margin of the floor could break the
invariant. Since the pool is immutable, that is a risk to watch (R-8).

**The gas reserve.** Prefunds are paid from a reserve tracked apart from
shielded value. The deployer seeds it, each executed batch adds its fees, and
EntryPoint refunds return to it. The reserve has no owner and no withdrawal
path. If an execution failed in a misconfigured pool, the reserve would pay
that operation gas once. Shielded value, nullifiers and the tree would stay
as they were.

The prototype tests this through the real EntryPoint, in three cases:

- **Normal operation.** The nullifiers are spent, and the fee moves from
  shielded value to the reserve.
- **Misconfigured pool.** The deployed floor makes this case unreachable.
  A pool compiled with a floor of one gas runs out of gas inside `execute`.
  Neither nullifier is spent, the tree count is unchanged, and shielded ETH
  (balance less reserve and credits) is unchanged; the reserve alone paid.
  The same operation sent again is refused on its used nonce, so the
  reserve pays once. The notes are then spent through `settle`.
- **Refused payout.** A payout to a contract that refuses ETH is credited, and
  the batch executes.

The tests are `nox/vyper/tests/test_shield_reserve.py`, `test_shield_floor.py`
and `test_shield_pool.py`.

**What the floor costs a user.** the fees of a batch must cover its gas limits,
floor included, at `maxFeePerGas`. The EntryPoint charges only the gas used,
plus its penalty on unused execution gas, and refunds the rest to the
reserve. On this path a user therefore pays for the floor, not for typical
use; the difference funds later prefunds.

**The limit this path has today.** ERC-7562 caps a UserOperation validation
at 500,000 gas (`MAX_VERIFICATION_GAS`). Validation includes the proof check.
Measured:

| Rate | Validation, N = 1 | the share of Pool | N = 8 | the share of Pool |
|---|---:|---:|---:|---:|
| 2^-4 | 1,185,734 | 185,734 | 1,259,171 | 259,171 |
| 2^-8 | 708,464 | 168,464 | 781,901 | 241,901 |
| 2^-12 | 583,970 | 163,970 | 657,407 | 237,407 |
| 2^-16 | 511,379 | 161,379 | 584,816 | 234,816 |

Every modelled final layer is over the cap. The share of the pool grows with the
the size of proof, because the proof is copied into memory once to call the
verifier. The pool calls the verifier inline for that reason: passing the
proof through an internal function copied it again and raised the pool
share above 400,000. Public bundlers will carry these operations only if the
verifier executes in about 335,000 gas at N = 1 and about 265,000 at N = 8,
for a proof near 37 KB. That budget is the requirement this design hands to
NON-OS/STARKs; `test_shield_gas.py` fails if the share of the pool at N = 1 ever
leaves the verifier less than 300,000. Until a final layer meets it, the
ERC-4337 path exists in the contract but no public bundler will take it.
