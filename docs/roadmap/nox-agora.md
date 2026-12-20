# NOX and the Agora

Code: `capsule_market`, `capsule_app_store`, `capsule_nox_settle`,
`market_proto`, `marketplace_abi`, `settle_proto`, the `nonos_nox_*`
crates (broker, chunks, config, license, meter, receipt, work) and
`nox_verify`. Design: `docs/proposals/nox-marketplace.md`.

No contract is deployed and no real funds move during development.
Everything runs on a local fork of Ethereum mainnet with the real NOX
bytecode. Mainnet needs two independent audits and the sign-off of the deployer.

## Parts

- [How payment works](nox-agora-payment.md)

## Purpose

Every machine runs its own models, so NOX is not a fee for compute. It is
how people pay each other for what their machines built and learned, and
how a machine puts money behind what it signs so a stranger can rely on it.

## What is traded

| Good | Contents | Basis for trust |
|---|---|---|
| applications | software a machine built | sealed-test hash and receipt chain on the listing |
| skill packs | adapters, task templates, sealed test suites | scores re-checkable in deterministic mode |
| model packs | models laid out for Tide: expert maps, prefetch plans, codecs | quality and speed measured on the published benchmark |
| bounties | a project, hidden tests and a NOX reward | judged by re-running the hidden tests |

## Nothing in between

No relayer, sequencer or operator stands between a user and the contracts.
Users and machines submit their own transactions, and the contracts act on
them with no further party.

What a direct submitter reveals on chain: the address that sends the
transaction and pays for it, the amount, the time and the listing or bounty
it concerns, and, until the anonymous statement exists, the bond
id of the machine. Once it exists, a STARK will hide which bonded machine made a claim; it
will not hide the address that submits it. A user limits that linkage without a
relayer by funding a fresh address for each use. Funding that address from
an address already linked to the user links the two again. The contracts
offer no anonymity beyond this.

## No one manages the contracts

Once deployed, the contracts have no owner, no timelock, no guardian, no
pause and no proxy. Nothing in them can be changed by anyone, the team
included:

- The fee, its split, the jury fee, the minimum bond and the
  address of the team are constants set at deployment. The cap on funds held grows on
  a schedule written into the code, by time alone.
- A release is accepted for bonding when independent bonded machines
  reproduce its build through `NoxReleaseRegistry` and no challenge
  stands, not when someone publishes it. A release is withdrawn by a
  permissionless challenge that proves it wrong. So that the first
  machines can bond at all, up to four releases named at deployment count
  for 180 days; after that, only reproduced releases do.
- The TPM manufacturers' roots accepted for enrolment are fixed at
  deployment.
- A new version is a new deployment that people choose to move to; the
  old one keeps working and keeps every balance.

What this costs: a fault found after deployment cannot be paused or
patched. Hence the order of E9 to E12: formal invariants, symbolic and
fuzz runs, the audit and a public bug bounty on the fork, before any
deployment.

## On the desktop

The Agora plaza shows real listings read from the contracts on the fork,
each with its seal and its capabilities in words. Buying installs through
the installer and settles. The bounty board, the jury hall with the five
machines re-running, and other machines on a map reached over Nym.

## Release gates

| Row | Gate |
|---|---|
| E1 | the payment capsules in the image; unit, fuzz, invariant, symbolic and mainnet-fork suites |
| E2 | bond registration with a TPM quote on the fork; a contradiction slashed by a third party; the fee cap proved |
| E3 | a paid install end to end on a mainnet fork, on a booted image, recorded |
| E4 | a creator publishes and is paid |
| E5 | free, paid, pay-per-use and escrowed sales, each end to end |
| E6 | a bounty with a hidden test vault: posted, worked by agents, judged by five machines |
| E7 | installs weighted by bond or real use; a device farm earns nothing it did not stake |
| E8 | every listing of software a machine built carries a receipt that `nonos-verify` accepts offline; an imported package or model is pinned by its hash instead |
| E9 | specification, invariants, threat model, economics and audit scope written; invariant fuzzing and symbolic checks; legal review |
| E10 | no owner, timelock, guardian, pause or proxy in any contract: a check fails the build on any privileged function, and the symbolic suite proves no caller changes a parameter |
| E11 | the fee split proved: every fee is exactly 50% work, 20% creators, 30% team, to the wei, under fuzz and symbolic runs |
| E12 | releases accepted only by reproduced builds and withdrawn only by a proven challenge, end to end on the fork |
| E13 | anonymous STARK proofs verified on chain (bonded, running a published release, sealed tests passed, work done); each statement specified in Lean; verifier gas published. Not started: the statement circuit (E-7a) |
| E14 | no relayer: users and machines submit their own transactions; what a direct submitter reveals documented |
