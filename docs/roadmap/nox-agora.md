# NOX and the Agora

Code: `capsule_market`, `capsule_app_store`, `capsule_nox_settle`,
`market_proto`, `marketplace_abi`, `settle_proto`, the `nonos_nox_*`
crates (broker, chunks, config, license, meter, receipt, work) and
`nox_verify`. Design: `docs/proposals/nox-marketplace.md`.

No contract is deployed and no real funds move during development.
Everything runs on a local fork of Ethereum mainnet with the real NOX
bytecode. Mainnet needs two independent audits and the sign-off of the deployer.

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

## How payment works

1. Machine bond (`NoxMachineBond`). A machine registers once with a TPM
   quote checked on-chain (P-256 precompile) while running a published
   release: one TPM, one machine. It locks NOX behind everything it signs.
   A machine caught contradicting itself (two statements about one boot, a
   result its own quote contradicts, a lost jury) can be proved wrong
   on-chain by anyone: half the bond goes to the prover, half to honest
   machines. Exit takes 21 days. There is no emission. A machine without a
   bond works fully offline from the market; a bonded one can sell, take
   bounties and sit on juries.
2. Settlement (`NoxWorkSettlement`). One escrow for every paid exchange:
   purchases, packs, pay-per-use and bounties. Payouts are pulled. The fee
   is 10% of each payment, fixed in the code: 50% to bonded machines for
   verified work, 20% to creators by verified install, 30% to the
   address of the team, which only receives.
3. Juries. Five bonded machines, drawn at random weighted by bond, re-run
   the hidden tests or a receipt locally. The majority decides, and the
   loser of a dispute pays.
4. Anonymous proofs, planned and not built. The design: a machine proves
   what a payment or a seat depends on without saying which machine it is:
   that it is bonded, runs a published release, passed the sealed tests, or
   did the work. A bonded machine would be one leaf of a commitment the bond
   contract keeps, and the proof would show membership and a one-time tag
   for the statement, so a machine cannot claim twice for one piece of work
   and is not named by the claim (`formal/Formal/Nox/Anon.lean`). The
   contracts would verify each proof on chain with a Vyper STARK verifier for
   `nox_verify` v4, whose gas is measured and published. The statement this
   needs, a private bonded leaf with a per-context tag, is a new circuit in
   NON-OS/STARKs, not started (row E-7a). Until it exists, the contracts
   identify each machine by its bond id and the signatures of its operator, and
   nothing in NOX is anonymous.

Payments in the Agora are not anonymous: a purchase, a payment channel and
an escrow settle in the open through the NOX contracts, and none of them
passes through a shielded pool. Three shielded pools exist apart from them:

- `nox/vyper/src/NoxShieldPool.vy`, tree height 32, written and tested and
  not deployed; its transfer proof and verifier are not built
  (`docs/security/private-transfers.md`).
- A pool at tree depth 26, deployed on Ethereum mainnet and pinned by
  address, first block and runtime hash in
  `userland/nonos_nox_config/src/deploy/mainnet.rs`; the wallet opens it
  (`userland/capsule_wallet_nonos/src/wallet/shield/`). No other network
  names one (`userland/capsule_wallet_nonos/src/wallet/chain_nets.rs`).
- The Shield pool on Sepolia, in Solidity, reached through landers and with
  a guardian that can pause withdrawals, both operators
  (`docs/security/private-transfers.md`).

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
