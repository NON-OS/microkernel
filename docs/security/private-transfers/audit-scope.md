# Private transfers: audit scope

[Private NOX transfers](../private-transfers.md) · what an audit of the
pool covers, what it relies on, and how to run every check.

## In scope

| File | Lines | What it holds |
|---|---:|---|
| [`nox/vyper/src/NoxShieldPool.vy`](../../../nox/vyper/src/NoxShieldPool.vy#L59 "settle") | 144 | construction, `settle`, `claim` |
| [`nox/vyper/src/shield_record.vy`](../../../nox/vyper/src/shield_record.vy#L19 "RECORD") | 82 | the packed record layout and its checks |
| [`nox/vyper/src/shield_statement.vy`](../../../nox/vyper/src/shield_statement.vy#L26 "words") | 59 | the 66 public words |
| [`nox/vyper/src/shield_ring.vy`](../../../nox/vyper/src/shield_ring.vy#L18 "RING") | 56 | the root ring and its window |
| [`nox/vyper/src/shield_spend.vy`](../../../nox/vyper/src/shield_spend.vy#L16 "spend") | 18 | nullifiers |
| [`nox/vyper/src/shield_payout.vy`](../../../nox/vyper/src/shield_payout.vy#L19 "pay") | 47 | bounded payouts and credits |

Compiled with Vyper 0.4.3 as pinned in [`nox/vyper/compiler.lock`](../../../nox/vyper/compiler.lock#L3 "vyper").

## Relied on, audited elsewhere

- The verifier contract and the transfer relation (NON-OS/STARKs): the pool
  pins the verifier by code hash and passes it the 66 words.
- The token: $NOX in its final implementation, out of this scope; the pool
  relies on 18 decimals, a supply below 2^61 units and exact transfers
  to and from the pool (`nox/vyper/docs/specification-shield.md`).
- The wallet: proving, note encryption and discovery
  (`userland/shield_core`); its outgoing seal and change derivation are
  modelled in `tests/shield_change.py`.

## Tests and tools

Run from `nox/vyper` with the pinned tools (`tests/requirements.txt`):

| Command | Checks |
|---|---|
| `pytest tests/test_shield_pool.py` | every path and refusal, the ring window at 8,191 and 8,192, races, credits |
| `pytest tests/test_shield_record.py` | the record and words against the model, pinned vectors, refusals, the parser fuzzed |
| `pytest tests/test_shield_conservation.py` | money conserved over random sequences (`SHIELD_EXAMPLES` raises the count) |
| `pytest tests/test_shield_notes.py` | the wallet note hashes against NON-OS/STARKs' vectors |
| `pytest tests/test_shield_change.py` | a sender recovers its change from records alone; the recipient learns nothing new; a seal key repeats only with its plaintext |
| `pytest tests/test_shield_gas.py -s` | E in total and by part, whole transactions |
| `NOX_ANVIL=<anvil> pytest tests/test_shield_fork.py -s` | end to end on a local node; the tree and the change of the sender rebuilt from calldata alone |
| `NOX_SHIELD_NODE=http://127.0.0.1:8545 pytest tests/test_shield_fork.py` | the same, on the devnet node after `nox/vyper/tools/devnet.py` (`operations.md`) |
| `pytest tests/test_shield_trust.py` | no state-changing entry but settle and claim; one user alone; the Poseidon2 tree rebuilt from records to every root |
| `pytest tests/test_shield_plan.py` | the deployment plan lands where it predicts, with the planned code |
| `python3 tools/check_no_privilege.py src/*.vy` | no privileged or upgrade path; bounded payouts only |
| `python3 tools/check_reentrancy.py src/*.vy` | every external call guarded |

The Lean model is `formal/Formal/Nox/Shield*.lean` ([Lean](lean.md)).
