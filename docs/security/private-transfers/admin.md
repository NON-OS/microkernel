# Private transfers: no admin

[Private NOX transfers](../private-transfers.md) · what is fixed at
deployment, how anyone checks it, and what that costs.

The pool has no owner, guardian, pause, upgrade proxy, `delegatecall`,
`selfdestruct` or setter. `tools/check_no_privilege.py` and
`tools/check_reentrancy.py` pass every source with 0 findings, in CI.

| Fixed at deployment | How anyone checks it |
|---|---|
| the address of the verifier | its code hash must equal the one the constructor is given, refused otherwise; compare it with NON-OS/STARKs' reproducible build |
| the token | NOX v2 address, from its own deployment |
| `root_0`, the root of the empty tree | recompute the Poseidon2 height-32 empty root from the reference; the constructor refuses a non-canonical word |
| the unit, value limit, ring size, proof maximum and payout gas | constants in the source |

The constructor takes `root_0` as an argument until NON-OS/STARKs publishes
the Poseidon2 parameters, when it becomes a constant in the source. Until
then a deployer could choose a root of a tree that already holds notes of
its own, so the deployment must be checked against the published value
(risk D-1).

`nox/vyper/tools/shield_plan.py` prepares the deployment for the deployer
to send, and sends nothing: from the deployer address and nonce, the
verifier address and code, NOX v2 address and the empty root, it builds
the unsigned transaction, predicts the address of the pool, refuses a zero or
non-canonical root, dry-runs the constructor on a local EVM, and gives a
`self_check` of the deployed code against the plan
(`tests/test_shield_plan.py`).

Nothing can be changed after deployment, which has costs:

- A bug in the relation, a proof layer, the verifier or the pool cannot be
  fixed in place. A corrected pool is a new deployment, and users move by
  withdrawing and depositing again.
- A future fork that reprices storage or calls cannot be adapted to; the
  payout gas bounds (2,300 and 60,000) have margin, not certainty (risk G-1).
- The earlier design association-set registry and amount policy are not
  carried over. A user who must show the history of a transfer can disclose a
  viewing key, which needs no contract.
