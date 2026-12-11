# NOX and the Agora

Code: `capsule_market`, `capsule_app_store`, `capsule_nox_settle`,
`market_proto`, `marketplace_abi`, `settle_proto`, the `nonos_nox_*`
crates (broker, chunks, config, license, meter, receipt, work) and
`nox_verify`. Design: `docs/proposals/nox-marketplace.md`.

No contract is deployed and no real funds move during development.
Everything runs on a local fork of Ethereum mainnet with the real NOX
bytecode. Mainnet needs two independent audits and the approval of the owner.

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
   is capped at 10% and changed only through a timelock: 70% to bonded
   machines for verified work, 20% to creators by verified install, 10% to
   the treasury.
3. Juries. Five bonded machines, drawn at random weighted by bond, re-run
   the hidden tests or a receipt locally. The majority decides, and the
   loser of a dispute pays.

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
| E8 | every listing carries a receipt that `nonos-verify` accepts offline |
| E9 | specification, invariants, threat model, economics and audit scope written; invariant fuzzing and symbolic checks; legal review by the owner |
