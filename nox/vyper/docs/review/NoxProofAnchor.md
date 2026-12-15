# Internal review: NoxProofAnchor

Internal code review. See `nox/vyper/docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Pass | the first pass, on the sources before this tree was published |
| Files | `nox/vyper/src/NoxProofAnchor.vy` (61 lines) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Tests | `tests/test_proof_anchor.py`, halmos `check_first_anchor_kept` (`symbolic/test/ProofAnchor.t.sol`) |

## Surface

| Function | Caller | Effect |
|---|---|---|
| `anchor(anchor, kind, scope)` | anyone | records the block of the first anchor of a nonzero value under kind 1 (`RELEASE_PROOF`) and a scope; a repeat call for the same triple does nothing |
| `anchoredAt(anchor, kind, scope)` | view | that block, or zero |

No funds, no owner, no setter, no external call.

## Findings

### A1 (Note) An anchor proves existence, not authorship

The block of the first anchor shows the value existed by then. The
sender is only in the log, not in storage, and anyone may anchor any
value, including a value seen in a pending transaction. A reader must
not take the anchor as a claim by any party.

### A2 (Note) The first anchor is kept

A second anchor of the same triple returns without writing or logging,
so the recorded block stays fixed
(`check_first_anchor_kept`). Only kind 1 is accepted and the zero value
is refused.

## Residual assumptions

- Block numbers as the chain reports them.
