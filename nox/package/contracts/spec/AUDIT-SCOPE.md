# Audit scope

Status: prepared for the deployer, who commissions two independent audits and
a bug bounty. This page is the brief each auditor receives.

## In scope

Every Solidity file under `nox/package/contracts/src/` at the commit named in
the engagement letter:
- NoxMachineBond and its libraries:
  - the TPMS_ATTEST parser;
  - the P-256 precompile call;
  - the Fenwick draw tree;
  - Statement hashing and recovery;
  - the id derivations;
  - the 7-day warm-up of new bond (`bond/BondState.sol`, `BondExit.warm`);
  - seat forfeits (`bond/BondForfeit.sol`).
- NoxWorkSettlement: listings, orders, channels, bounties, fee pools and
  credit.
- NoxJury: draw, commit-reveal and resolve; seat forfeits
  (`jury/JurySeats.sol`); the appeal window, appeal panels, deposits and
  their credit (`jury/JuryAppeal.sol`).
- NoxReleaseRegistry: anchors, attestations, challenges (RELEASE-REGISTRY).
- NoxProofBounty: public and sealed-tests bounties, seal keys and seals
  (`proof/ProofSeal.sol`), and the default of the poster (PROOF-BOUNTY).
- The deployment script (`script/Deploy.s.sol`, `script/deploy/`)
  and the address-prediction step that pairs the five contracts.

## Size

Lines of code, blank lines and comments left out, of `src/` as last changed
at 2ba514892 (unchanged through cfc51ed6c), counted by the script in this
section commit message:

| Part | Lines |
|---|---:|
| `bond/` and NoxMachineBond.sol | 569 |
| `settlement/` and NoxWorkSettlement.sol | 663 |
| `jury/` and NoxJury.sol | 336 |
| `registry/` and NoxReleaseRegistry.sol | 238 |
| `proof/` and NoxProofBounty.sol | 281 |
| `lib/` (parser, P-256 call, draw tree, statements, ids, flows, splits) | 460 |
| `common/` (the guard) | 37 |
| `interfaces/` | 602 |
| **All of `src/`, 55 files** | **3,186** |
| `script/` (the deployment and its checks) | 322 |

The tests, attack suites, invariant handlers and proofs that hold these
are listed in INVARIANTS (Evidence) and THREAT-MODEL; the auditor receives
them as context, not as scope.

## Questions for the auditors

1. Can any sequence of calls move NOX out of any of the five contracts
   beyond what the caller was credited? (INVARIANTS I1–I4, I21, R and P
   balance sheets)
2. Can a machine be slashed without proven lying, or escape a slash it
   earned?
3. Can a registration succeed without a valid P-256 signature over a quote
   that carries the right nonce and a published PCR digest? Can the parser
   be confused by any length field?
4. Can a voucher signed for one channel, chain or contract settle another?
   Can `settled` move backwards?
5. Can a jury be drawn with fewer than five distinct eligible jurors, or
   with an excluded machine? Can a juror change their vote after seeing
   others? Can bond that has not warmed sit on a panel (I19)? Can a
   forfeit take more than a seat lock, take from a juror that kept its
   seat, or revert a verdict (I20)? Can an appeal be made twice, after
   its window, or settle a verdict its client never hears (I21)?
6. Can the guardian or the timelock move funds, or block exits?
7. Does the real NOX V3_1 token (fee on transfer, blacklist, zero-amount
   revert, pause) break any of the above? Behaviour must be read from the
   live bytecode, not from its interface.
8. Gas: can any user-reachable path be made to exceed the block gas limit?
9. Can a poster of a sealed-tests bounty keep the reward without sealing
   a key the drawn jurors can open?

## Materials

- `abi/NOX_WORK_V1.md` and `abi/NOX_WORK_V1_2.md`: the interface.
- The specs of this directory: SPEC, INVARIANTS, THREAT-MODEL, TPM-QUOTE,
  RELEASES, RELEASE-REGISTRY, PROOF-BOUNTY, ECONOMICS, GOVERNANCE, DEPLOY
  and GAS.
- The attack suite (`test/attack/`), one test per attack THREAT-MODEL
  names, and the static checks `tools/check.sh` runs:
  `tools/named_tests.py` (every test a spec cites exists),
  `tools/pull_only.py` (NOX leaves only by a pull),
  `tools/errors_tested.py` (every error raised is expected by a test),
  `tools/events_tested.py` (every log emitted is checked by a test),
  `tools/kinds_parity.py` (every call the kind table of the OS sends exists on
  its contract),
  `tools/doc_numbers.py` (DEPLOY quotes GAS) and `tools/capture_sim.py
  --check` (ECONOMICS capture table).
- The test suites, with the exact commands and their output:
  - unit;
  - invariant;
  - symbolic;
  - mainnet-fork end to end, run against NOX at
    `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` and its implementation
    `0x9bf9d1dc66c7c571b59f5a9195f46d2d19cdfb3c`.
- Real TPM quotes from the vendors listed in TPM-QUOTE, once collected.

## Out of scope

- The NOX token and its Safe.
- The OS-side capsules (`capsule_payment`, `capsule_nox_settle`).
- The registrar off-chain checks.
- The existing eight NOX contracts in `abi/NOX_CONTRACTS.md`.

Findings that touch any of these are still welcome, and are reported
separately.

## Bug bounty brief

The bounty covers the in-scope contracts once deployed.

| Severity | Meaning |
|---|---|
| Critical | loss or freeze of user funds; slash without proof |
| High | unearned credit; jury manipulation without the bond share ECONOMICS assumes |
| Medium | griefing that costs others more than the attacker |

The deployer sets the amounts and the venue.
