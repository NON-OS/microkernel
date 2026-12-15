# Internal review: NoxChunkEscrow

Internal code review. See `nox/vyper/docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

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
`tests/test_escrow_pins.py` mapped to each finding below.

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

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### F1 (Note) Time guards are disjoint

`deliver` needs now <= deadline and `refund` of a Funded order needs
deadline < now; `dispute` needs now <= deliveredAt + window and
`release` needs deliveredAt + window < now. No block admits both members
of a pair, so no race decides the outcome. Tests:
`test_deliver_at_the_deadline_is_in_time_and_once`,
`test_release_needs_a_delivery`, `test_refund_refusals`.

### F2 (Note) A delivered key is public

`deliver` logs the key and `keyOf` returns it. Anyone holding the cipher
package decrypts it once the order is delivered. This is stated in
`nox/vyper/docs/threat-model.md`; the OS makes each order under a fresh key. A
seller who reuses a key across orders opens all of them at the first
delivery.

### F3 (Low) A wrong refund commitment locks the order

`refund` credits only the address whose commitment is in the terms. A
buyer who commits to an address it cannot use, or loses the salt, has no
other route: a Disputed or expired Funded order then stays held for good.
The OS builds the commitment (`userland/nonos_nox_chunks`, `refund_commit`)
and the wallet keeps the salt; the contract cannot recover a lost one.

### F4 (Low) Tokens other than NOX at a deposit address are stranded

The forwarder approves any token the escrow names, but the escrow only
ever names NOX. Another ERC-20, or NOX sent after a sweep with no subsequent
refund call, has no path out except a further `refund` call for NOX. ETH
sent to a deposit address is refused (no payable function).

### F5 (Low) Disputes reach chunks of packages up to 2^40 chunks

`MAX_DEPTH` is 40, so a Merkle path proves at most 2^40 leaves (1 TiB of
content). A chunk deeper than that cannot be disputed. Listings carry
packages far below this; `contentLen` is not bounded on funding.

### F6 (Note) Merkle leaves and nodes cannot be confused

A leaf hashes 96 bytes (tree, index, hash) and a node 64 bytes, so a node
cannot be presented as a leaf without a keccak collision. The index is
inside the leaf, so a path for chunk `i` cannot stand for another index;
sorted pairs drop the direction bits without opening a second position.
A seller whose own `chunkRoot` holds two plain leaves for one index can
be disputed through the false one; that harms only the seller who built
it. Tests: `test_a_bad_chunk_is_disputed_inside_the_window`,
`test_a_good_chunk_cannot_be_disputed`,
`test_a_one_chunk_package_and_the_last_padded_chunk`.

### F7 (Note) Exact amounts or revert

`nox_flow.pull` and `send` compare the balance before and after and
revert on any difference ("fee charged"). A token that charged a fee on
these transfers would make every order fail to fund, never under-fund it.
`tests/test_fork_market.py` exercises the escrow against the final
$NOX implementation on a mainnet fork; its result is part of row E-8.

### F8 (Note) Reentry

`fund`, `fundFrom`, `refund` and `withdrawCredit` are `@nonreentrant`
and are the only escrow functions with external calls (NOX, and the
forwarder clone whose code the constructor pins byte for byte).
`deliver`, `dispute` and `release` make no external call. Credits are
zeroed before the transfer in `withdrawCredit`.

### F9 (Note) Solvency

Every path that credits moves the same amount out of `held` (release,
refund) or in through an exact pull (sweep).
`tests/test_escrow_invariant.py` drives random sequences of every call
and checks after each step the results of the Lean model: `held` is
exactly the open orders, the balance is exactly credits plus held plus
pooled (`esc_solvent`), a settled order never changes, a refund is whole,
and no token is made or lost. `EscrowInv.lean` (`step_inv`) proves the
invariant is kept by every call on the model.

### F10 (Low) The cap can refuse an order

`fund` reverts when the held total would pass the cap of the day, which
starts at deployment (`settle_ledger.vy`). An order refused here is not
charged; the OS must show the refusal rather than retry.

## Not found

No path moves a held amount except release, refund or sweep; no path
credits an address other than the payee, the team, the pools or the
committed refund address; no caller can choose the code a deposit
address runs.

## Residual assumptions

- The keccak-256 and CREATE2 rules of the EVM as specified.
- $NOX transfers move the exact amount (F7).
- The OS builds terms, commitments and keys as `nonos_nox_chunks` does.
