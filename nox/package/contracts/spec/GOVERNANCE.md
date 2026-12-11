# Governance and guarded launch

Status: DESIGNED. This page lists who can change what, how fast, and what
nobody can change.

## Immutable core

- No proxies, no `selfdestruct`, no delegatecall, no owner.
- The NOX address, the treasury, the timelock, the guardian, the jury,
  the bond/settlement pairing and the two clients of the jury (the release
  registry and the proof bounty) are constructor immutables.
- The constants in SPEC (exit delay, jury size, the fee cap of 1000 bps,
  epochs, windows) are compile-time constants.
- Changing any of them means deploying new contracts. Users move by choice:
  they exit and re-bond, and they withdraw credit. Nothing migrates their
  funds for them.

## Roles

| Role | Holder | Powers |
|---|---|---|
| Timelock | An OpenZeppelin TimelockController. Proposer and executor are the project 3/5 Safe `0x3a52…7Ccc`; minimum delay 7 days | fee within the cap, jury fee, minimum bond, caps, release publish and revoke, enrolment roots, unpause |
| Guardian | A Safe separate from the proposer of the timelock, or the same Safe as a separate address, as the deployer configures it | pause inflows, revoke a release |

**Neither role can:**
- move, credit or debit any balance;
- slash;
- change a jury outcome;
- shorten an exit;
- raise the fee above 10%.

This holds by construction, and is tested as invariant I17.

## Guarded launch

Launch is staged. Each stage raises the caps by a timelock proposal that
cites the evidence for the stage:

1. **Fork rehearsal.** The full end-to-end suite passes on a mainnet fork
   with the real NOX bytecode, and the project the signers of Safe review the
   transcript.
2. **Audits.** Two independent audits of the AUDIT-SCOPE, with findings
   fixed or accepted in writing by the project the signers of Safe.
3. **Bug bounty.** The bounty is live before any cap is raised above the
   initial cap; the project the signers of Safe fund it.
4. **Fee exemption.** The token Safe makes all five contracts fee exempt, and
   anyone can verify it on chain.
5. **Initial caps.** The bond cap and the settlement cap are each set to a
   small total, chosen so that the worst case is an acceptable loss.
6. **Raises.** Each raise needs:
   - no open critical finding;
   - at least one full epoch at the current cap without an incident;
   - total active bond large enough for the capture bound in ECONOMICS.

A cap only limits new inflows. Lowering a cap never traps funds.

## Emergency

- **On suspicion of a bug:** the guardian pauses inflows. Every exit path
  stays open: withdrawals, settles, closes, escrow resolution and verdicts.
- **On a compromised release:** the guardian revokes it.
- **Recovery:** the timelock unpauses after the delay, or the project
  deploys a fixed version and users move by choice.

## What governance does not reach

The NOX token itself. Its Safe can change the token fee, blacklist, pause
state and implementation (THREAT-MODEL T10). The fee exemption that these
contracts need is also the Safe to grant or remove.
