# Private transfers: no admin

[Private NOX transfers](../private-transfers.md) · what is fixed at
deployment, how anyone checks it, and what that costs.

The pool has no owner, guardian, pause, upgrade proxy, `delegatecall`,
`selfdestruct` or setter. [`nox/vyper/tools/check_no_privilege.py`](../../../nox/vyper/tools/check_no_privilege.py#L138 "findings") and
`nox/vyper/tools/check_reentrancy.py` pass every source with 0 findings, in CI
([workflow](../../../.github/workflows/nox-vyper.yml#L74-L76 "check_no_privilege")).

| Fixed at deployment | How anyone checks it |
|---|---|
| the verifier address | its code hash must equal the one the constructor is given, refused otherwise ([`__init__`](../../../nox/vyper/src/NoxShieldPool.vy#L51 "codehash")); compare it with NON-OS/STARKs' reproducible build |
| the token | $NOX, `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`, in its final implementation since block 26,574,147 |
| the empty tree root, the unit, value limit, ring size, proof maximum and payout gas | constants in the source; the empty root is NON-OS/STARKs' Poseidon2 reference value, checked against its vectors by [`tests/test_shield_pool.py`](../../../nox/vyper/tests/test_shield_pool.py#L53 "test_the_empty_root_is_the_poseidon2_reference") |

[`nox/vyper/tools/shield_plan.py`](../../../nox/vyper/tools/shield_plan.py#L70 "plan") prepares the deployment for the deployer
to send, and sends nothing: from the address of the deployer and nonce, the
verifier address and code and $NOX address, it builds the unsigned
transaction, predicts the address of the pool, dry-runs the constructor on a
local EVM, and gives a
[`self_check`](../../../nox/vyper/tools/shield_plan.py#L106 "self_check") of the deployed code against the plan
([`tests/test_shield_plan.py`](../../../nox/vyper/tests/test_shield_plan.py#L38 "self_check")).

Nothing can be changed after deployment, which has costs:

- A bug in the relation, a proof layer, the verifier or the pool cannot be
  fixed in place. A corrected pool is a new deployment, and users move by
  withdrawing and depositing again.
- A future fork that reprices storage or calls cannot be adapted to; the
  payout gas bounds (2,300 and 60,000, [`pay`](../../../nox/vyper/src/shield_payout.vy#L26 "gas")) have margin, not certainty (risk G-1).
- The earlier design association-set registry and amount policy are not
  carried over. A user who must show the history of a transfer can disclose a
  viewing key, which needs no contract.
