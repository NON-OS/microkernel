# Private transfers: no admin, and how the figures were measured

[Private NOX transfers](../private-transfers.md) · the zero-admin rules and the measurement harness.

## (d) No admin

The pool carries no owner, guardian, pause, upgrade proxy, `delegatecall`,
`selfdestruct` or setter. Fixed at deployment: the EntryPoint, the verifier
address and its code hash, the asset list (ETH and the NOX token), the unit,
the tree height, the stake, and the execution gas constants. The EntryPoint
v0.8 singleton has no admin either. The pool must pass `check_no_privilege.py`
and `check_reentrancy.py` with 0 findings, as the NOX contracts do.

This has costs. A bug in the relation, a proof layer or the pool cannot be
fixed in place; a corrected pool is a new deployment, and users move by
withdrawing and depositing again. The old design association-set registry
and amount policy are not carried over. A user who needs to show a
the history of transfer can disclose their viewing key, which needs no contract.

## How the figures were measured

The pool prototype is in Vyper 0.4.3 (the `compiler.lock` version), run on
py-evm Prague rules through titanoboa 0.2.8. EntryPoint v0.8 is deployed
from the bytecode of `@account-abstraction/contracts` 0.8.0.

- The prototype reads packed records in place, claims nullifiers in
  transient storage, inserts into the frontier and computes one root per
  batch.
- Proofs are random bytes of the size of the model, so their calldata is priced
  as a real proof would be: almost every byte nonzero.
- The stand-in verifier burns the execution gas of the model and touches no
  storage.
- Steady-state figures start from a tree of about 2^29 subtrees with 15
  frontier bits set.
- Totals are the larger of 21,000 plus 4 and 16 gas per byte plus execution,
  and the EIP-7623 floor.
- An earlier prototype in the same harness confirmed the frontier tree
  against a reference tree, the refusal of double spends, and the refusal of
  an edited gas word.

The harness lands with the pool as `nox/vyper/tests/test_shield_gas.py`.
