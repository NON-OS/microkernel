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
in [the findings](NoxShieldPool-findings.md) means: no way was found to take funds from the pool given a sound
verifier of the documented relation. The pool takes on the word of the
verifier alone that the nullifiers are of real unspent notes, that
values are conserved and below 2^61, that the new root is the old root
with the three commitments inserted at the count, and that the proof is
bound to all 66 words. A verifier wrong on any of these lets a record
take every deposit (`shield_plan` accepts such a verifier today, C-4).
The pool cannot be deployed from this tree.

## Parts

- [Findings S1 to S10: credits, proofs in flight, sync, pinning and limits](NoxShieldPool-findings.md)
- [Notes S11 to S15, what was found sound, open points and residual assumptions](NoxShieldPool-notes.md)
