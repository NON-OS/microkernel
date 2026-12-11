# Governance

Who can change what in the reference contracts, as the code allows it.
These contracts are a test reference and are never deployed (see The
timelock, below).
The roles are in `src/common/Guarded.sol`; each guarded contract checks
`msg.sender` against two immutable addresses, `timelock` and `guardian`.

## What no one can change

- There is no proxy, `selfdestruct`, `delegatecall` or owner.
- The token, the treasury, the timelock, the guardian, the bond,
  settlement and jury pairing and the two clients (release registry and
  proof bounty) are constructor immutables.
- Exit delay, warm-up, jury size and windows, epoch, grace, delivery
  window, claim limits and the 1000 bps fee cap are compile-time constants
  ([SPEC.md](SPEC.md)).
- Changing any of these means deploying new contracts. Nothing migrates
  funds: a user exits and withdraws.

## Powers

| Contract | Timelock only | Timelock or guardian |
|---|---|---|
| NoxMachineBond | `publishRelease`, `setEnrolRoot`, `setMinBond` (not 0), `setCap`, `unpause` | `pause`, `revokeRelease` |
| NoxWorkSettlement | `setFeeBps` (at most 1000), `setJuryFee`, `setCap`, `unpause` | `pause` |
| NoxReleaseRegistry | `setFees(juryFee, stake)`, `unpause` | `pause` |
| NoxProofBounty | `setJuryFee`, `unpause` | `pause` |
| NoxJury | none | none |

A pause stops only new inflows and new work: registration, re-attestation
and top-ups on the bond; listings, purchases, contests, challenges,
channel opens and top-ups, bounty posts and claims on the settlement;
anchors, attestations and challenges on the registry; posts and commits on
the proof bounty. No pause stops an exit, a withdrawal, a settle, a close,
a confirm or collect, a lapse, a verdict, a lock release or a pool claim
(I17).

Neither role can move, credit or debit a balance, slash, change a verdict
or shorten an exit (I6, I17). What the roles can do indirectly:
- revoking a release makes its machines ineligible for new locks, draws
  and listings until they re-attest;
- `setEnrolRoot` decides which keys can register;
- `setMinBond` changes `seatLock` for every later seat, claim and appeal;
- a cap set below what is held blocks new inflows and traps nothing.

## The timelock

The contracts trust whatever address they are given as `timelock`; its
delay is a property of that contract, not of these, and nothing in this
reference checks it. Tests construct the contracts with test addresses
in both roles.

This reference set is never deployed. It exists as the reference
implementation for the differential fuzz in `nox/vyper/tests`. The only
deployable set is the Vyper set in `nox/vyper`, deployed by
`nox/vyper/tools/deploy_plan.py`, which has no owner, admin, timelock,
guardian or pause.

## The token

$NOX is outside these contracts' governance. At implementation
`0x961df76e76c4455fb7580A5E0330F03e4C07d409`, active since block
26,574,147, it has no upgrade, blacklist, pause or mint function, and its
Safe can only lower the 0% buy and 3% sell tax on the listed pair.
