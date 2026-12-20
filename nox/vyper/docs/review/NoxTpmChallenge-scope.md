# Internal review of NoxTpmChallenge: scope and method

This page covers what the review of NoxTpmChallenge read, how it read it,
the external surface, and what stays open or assumed.

## Scope

| Item | Value |
|---|---|
| Pass | a second pass, before this tree was published |
| Files | `NoxTpmChallenge.vy`, `tpm_state.vy`, `tpm_challenges.vy`, `tpm_audit.vy` (333 lines), the interface `INoxTpmBond.vyi`, and the bond functions it calls (`juryReady`, `machineOf`, `slashFor`, `drawWeight`, `sample`) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | [TPM challenge](../specification-tpm-challenge.md); no Lean model |
| Tests | `tests/test_tpm_challenge.py` (9), `tests/test_tpm_audit.py` (3), `tests/test_tpm_split_panel.py` (5), `tests/test_tpm_key_moves.py` (6), `tests/test_tpm_audit_world.py` (4) |
| Audit-scope questions | 1, 2, 6 |

## Method

Line by line read of every external function and the internal functions
they reach; every path from `challenge` and `audit` to `onVerdict`
traced through `held` and `credit`; the audit seed read against the
draw tree it samples; the order of checks, writes and external calls
checked in each function; each test mapped to the finding it proves.
The juror check itself (`userland/nsh_ek`) runs off chain and was read
only for what a juror verifies.

## Surface

| Function | Caller | Effect |
|---|---|---|
| `challenge(machineId)` | anyone, with the jury fee, while the jury is ready | a jury of five that excludes the machine; one open challenge per machine |
| `audit()` | anyone, once per epoch of 7,200 blocks, in the 256 blocks after its first | a challenge at no fee on the machine the bond samples for the seed, the caller as challenger |
| `onVerdict(...)` | the paired jury only | GENUINE: cleared; three or more jurors on not genuine: `slashFor`, half the bond to the challenger; the fee split among the winners, the remainder burned; a panel that reached neither, and a failed jury, burn the fee |
| `withdrawCredit(to)` | a credit holder | credit sent |
| `challengeOf`, `audited`, `challengeCount`, `machineOfJury` | views | the open challenge, the epochs audited, the count per machine |

No owner, admin, pause, setter or upgrade path. The constructor refuses
a bond that does not name this contract as its `tpmChallenge`. The only
bond power it holds is `slashFor`; it locks nothing.

## Open

- A split TPM panel still moves the seat locks of the jurors who voted
  genuine to the minority (T12); changing it is a change to the jury.
- The transport of T2: how a juror reaches the endpoint the operator
  publishes, and how the evidence a machine shows is authenticated on the
  way, are not written; `userland/nsh_ek/src/juror.rs` takes both from
  its caller. No OS component drives it yet.

## Residual assumptions

- A majority of bonded stake is genuine machines with honest jurors
  (T7).
- Jurors run the check of `userland/nsh_ek` against the pinned vendor
  roots, and the vendor roots certify only genuine TPMs.
- The jury and the bond as their own reviews state.
- $NOX transfers and burns move the exact amount.
