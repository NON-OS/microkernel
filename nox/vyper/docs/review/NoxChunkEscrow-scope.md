# Internal review of NoxChunkEscrow: scope and method

This page covers what the review of NoxChunkEscrow read, how it read it, the
external surface, what it looked for and did not find, and what stays
assumed.

## Scope

| Item | Value |
|---|---|
| Pass | the first pass, on the sources before this tree was published |
| Files | `nox/vyper/src/NoxChunkEscrow.vy`, `nox/vyper/src/NoxDepositForwarder.vy`, `nox/vyper/src/escrow_chunk.vy` (617 lines), and the parts of `nox_flow.vy`, `settle_ledger.vy`, `settle_pools.vy` and `fee_split.vy` the escrow initializes |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `formal/Formal/Nox/Escrow.lean`, `EscrowInv.lean`, `EscrowRun.lean`, `Forwarder.lean`; `nox/vyper/docs/specification-escrow.md` |
| Audit-scope questions | 1, 2, 7, 10, 11 |

## Method

Line by line read of every external function and every internal function
it reaches; each state transition checked against the time guards of the
others; each external call checked for reentry and exact amounts; the
chunk check read against `userland/nonos_nox_chunks`; the tests in
`tests/test_escrow.py` (33), `tests/test_escrow_invariant.py` and
`tests/test_escrow_pins.py` mapped to each finding in
[the findings](NoxChunkEscrow-findings.md).

## Surface

| Function | Caller | Guard | Effect |
|---|---|---|---|
| `fund(t)` | anyone | token is NOX, amount and payee nonzero, window equals 3 days, now <= deadline <= now + 7 days, order new, held under cap | order Funded, amount pulled whole from the caller |
| `fundFrom(t, amount)` | anyone | `amount == t.amount`, the checks of `fund` | clone deployed at the CREATE2 deposit address if absent, amount pulled from it |
| `deliver(t, key)` | `t.payee` | Funded, now <= deadline, `keccak256(key) == t.keyCommit` | Delivered, key stored and logged |
| `dispute(t, i, ...)` | anyone | Delivered, now <= deliveredAt + 3 days, chunk proven bad | Disputed |
| `release(t)` | anyone | Delivered, deliveredAt + 3 days < now | Released; payee credited amount less the fee, fee split to team and epoch pools |
| `refund(t, to, salt)` | anyone | `to` nonzero and committed, not Delivered, Funded or never funded only after the deadline | whole amount credited to `to` (Funded or Disputed), then any NOX at the deposit address swept to `to` |
| `withdrawCredit(to)` | credit holder | `to` nonzero, credit nonzero | credit zeroed, then sent |
| `claim_pool`, `roll_pool` | as `settle_pools.vy` | as `settle_pools.vy` | pool shares |

No function compares `msg.sender` with a contract-wide value; the only
sender checks are `t.payee` in `deliver` and the escrow in the forwarder.
No owner, admin, pause, setter or upgrade path (`tests/test_autonomy.py`).

## Not found

No path moves a held amount except release, refund or sweep; no path
credits an address other than the payee, the team, the pools or the
committed refund address; no caller can choose the code a deposit
address runs.

## Residual assumptions

- The keccak-256 and CREATE2 rules of the EVM as specified.
- $NOX transfers move the exact amount (F7).
- The OS builds terms, commitments and keys as `nonos_nox_chunks` does.
