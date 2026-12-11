# Mainnet dossier of the NOX set

This page is the deployment of the Vyper set on Ethereum mainnet as it is
prepared, not as it is done. Nothing here deploys or sends a transaction:
every step below runs in a local EVM or reads public chain state. The set
is deployed only after every NOX row of
[`docs/release/0.9.4/privacy.md`](../release/0.9.4/privacy.md) has passed
and on an explicit decision taken at that time (row E-10).

## Inputs the deployment needs

`nox/vyper/tools/deploy_plan.py` builds the thirteen transactions from one
configuration. Its mainnet values are not in the tree yet; each is a
decision.

| Key | What it is |
|---|---|
| `deployer`, `nonce` | the account that sends the thirteen transactions and its next nonce; every address follows from these two |
| `token` | $NOX, `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` |
| `team` | the receive-only address the settlement and escrow name for the team share (pending owner decision: keep, or redirect to creators, work pool or burn) |
| no `treasury` | owner decision: burn. The set burns what a treasury received (review T1, `burn` on $NOX); the settlement sends a jury fee with no winner and split remainders to the unspendable 0x...dEaD address (review T1b; the supply is not reduced, unlike the T1 burns); `deploy_plan.py` refuses a configuration that names a treasury |
| `enrol_roots` | the TPM enrolment roots of the founding machines, at least 25 so a jury can be drawn; every later key is admitted by a jury through `NoxEnrolment` |
| `genesis_images` | the release images whose ids count for the first 180 days |
| `min_bond`, `bond_cap_start`, `bond_cap_ceiling` | the bond floor and cap schedule |
| `cap_start`, `cap_ceiling`, `jury_fee` | the settlement cap schedule and jury fee |
| `registry_jury_fee`, `registry_stake`, `bounty_jury_fee`, `enrol_jury_fee` | the registry, bounty and enrolment fees and the registry stake |
| `escrow_cap_start`, `escrow_cap_ceiling` | the escrow cap schedule |

The devnet values, the only complete configuration in the tree, are
`config()` in `nox/vyper/tools/devnet.py`.

## The dossier

`nox/vyper/tools/mainnet_dossier.py CONFIG.json [CHAIN_ID]` prints, for
each transaction in nonce order: the predicted address, the keccak-256 of
the initcode the deployer signs, the keccak-256 of the compiled runtime,
and the pin the OS carries for the address in `nonos_nox_config` (the
keccak-256 of the full deployed runtime, immutables included). It runs
`deploy_plan.plan()` and deploys the set in a local titanoboa EVM twice, a
week apart. A contract whose runtime differs between the two holds the
time of its deploy block and is reported `after deploy`.

| Order | Contract | Pin known before the deploy |
|---|---|---|
| 0 | NoxV4Openings | yes |
| 1 | NoxV4Verifier | yes |
| 2 | NoxQuoteCheck | yes |
| 3 | NoxMachineBond | no: genesis time |
| 4 | NoxWorkSettlement | no: cap schedule starts at its deploy time |
| 5 | NoxJury | yes |
| 6 | NoxReleaseRegistry | yes |
| 7 | NoxProofBounty | yes |
| 8 | NoxDepositForwarder | yes |
| 9 | NoxChunkEscrow | no: cap schedule starts at its deploy time |
| 10 | NoxListingRegistry | yes |
| 11 | NoxProofAnchor | yes |
| 12 | NoxEnrolment | yes |

`nox/vyper/tests/test_mainnet_dossier.py` runs the tool on the devnet
configuration and holds it to what the OS already carries: every address
is the one `userland/nonos_nox_config/src/deploy/devnet.rs` names, every
pin is the hash in `devnet_pins.rs`, and exactly these four contracts are
`after deploy`.

## Parameters of the set

No contract has an owner, admin, pause, setter or upgrade path
(`nox/vyper/tests/test_autonomy.py`). Every parameter is one of three
kinds: a constant in the source (the same in every deployment), an
immutable the constructor fixes from the configuration above, or a
schedule that starts at the deploy block and moves by a fixed rule.

| Parameter | Kind | Value |
|---|---|---|
| fee on every settlement | constant | 10% of the amount; of it 30% team (pending owner decision), 20% creators pool, 50% work pool (working machines by fee, winning jurors by verdict) |
| bond warm-up, exit delay | constant | 7 days, 21 days |
| genesis period | constant, from deploy | 180 days |
| seat lock | immutable rule | `minBond / 10` |
| draw epoch | constant | 7,200 blocks (review J1); a weight change counts from the next epoch, so warm-up is up to one day longer and an exiting machine stays in the tree up to one day, skipped as inactive |
| jury | constant | 5 seats, majority 3, 64 tries, draw delay 5 blocks, commit, reveal and appeal 2 days each, appeal deposit 5 seat locks |
| release registry | constant | quorum 3, window 7 days, at most 9 attesters |
| escrow | constant | delivery at most 7 days after funding, dispute window 3 days |
| settlement | constant | escrowed order window 3 days, channel grace 1 day, 64 vouchers a batch |
| bounties | constant | at most 8 claims, reveal at least 1 day |
| `minBond`, `team`, enrolment roots, genesis releases | immutable | the configuration values above |
| burns | constant rule | a failed release jury burns its fee (review R1); the bond pot with no active bond, split and share remainders, and the fee of a failed jury on an unsealed bounty burn too (review T1); each with `burn` on $NOX, only for a non-zero amount, with an event |
| challenges | constant | each release claim and listing score takes up to 2^32 challenges, each on a jury of its own, one open at a time (reviews R2, S1) |
| jury fees, registry stake | immutable | the configuration values above |
| bond cap, settlement cap, escrow cap | schedule from the deploy block | `min(ceiling, start * 2^years)`: doubles each year to the ceiling |

## Eligible machine minimum: owner decision, fully autonomous

Owner decision: fully autonomous; minimum 25 by constant (unit J2). No
owner, admin or setter can change it; the contracts switch jury work on
and off by their own count.

A jury draw seats five distinct machines that are active, not excluded,
and have free bond of at least the seat lock, within 64 samples weighted
by bond. Excluded machines still take samples. Exclusions: an order
dispute 1 (the seller), its appeal 6; a release challenge up to 9 (the
attesters), its appeal up to 14. Simulated failure of one draw with equal
bond per machine (200,000 runs each):

| Case | Machines | Excluded | Draw fails |
|---|---:|---:|---:|
| order dispute | 8 | 1 | under 0.001% |
| order appeal | 11 | 6 | 1.1% |
| release challenge | 14 | 9 | 4.4% |
| release appeal | 20 | 14 | 1.6% |
| release appeal | 25 | 14 | under 0.001% |

The rule in the contracts:

- `DRAW_CAP_MULT = 6`: the draw weight of a machine is its warmed bond up
  to 6 x `minBond`. Bond above that still backs slashing and its reward
  share; it adds no draw weight.
- A machine is counted, and has draw weight, only while it is active, its
  free bond covers the seat lock, its warmed bond is at least `minBond`
  and its latest release counts; every counted weight is then between
  `minBond` and 6 x `minBond`.
- `drawCount()`: the machines with draw weight as the epoch began
  (review J1), less every one that lost it since, with the genesis
  release machines counted only while `GENESIS_PERIOD` lasts, so the end
  of that period drops them at once; a reattest off a genesis release
  is not a loss. The jury works the count out from words the bond stores. `prune(machineId)`, open to anyone,
  brings a machine on a release that stopped counting to zero; reattest
  and every draw that skips a machine do the same.
- `MIN_JURY_MACHINES = 25`: `juryReady()` is true while `drawCount()` is
  at least 25. Below that, new jury work is refused: escrowed buys, score
  challenges, release challenges and bounty posts that a jury judges. A
  dispute already open is not refused: if its draw cannot seat five, the
  jury fails into the refund path the contract already has.
- `MIN_DRAWABLE = 11`: a draw seats only while `drawCount()` is at least
  its exclusions plus 11; otherwise it fails into the refund path.
- Bounds (`Formal/Nox/DrawCap.lean`): with 25 or more counted machines,
  no machine holds more than 6/(6+24) = 1/5 of the draw weight; with 11 or
  more machines a draw may seat, one capped machine holds at most
  6/(6+10) = 37.5% of their weight (`panel_floor`), and the count the
  jury works out never exceeds the machines a draw can seat
  (`DrawCount.lean`, `count_bound`); five distinct seats
  still limit it to one seat of five.
- Size: the count words live in the bond and the arithmetic in the jury,
  which reads the genesis end from the bond at construction. Deployed
  code, immutables included: NoxMachineBond 23,713 B, 863 under EIP-170;
  NoxWorkSettlement 23,500 B, 1,076 under; NoxJury 17,570 B; all `codesize`.
- Gas, cold, against the code before J2 on the same 25 machines
  (`nox/vyper/docs/gas.md`): `finalize` +114k, the largest, as each of the five
  forfeiting jurors syncs its draw weight, with about 30k of that in the
  release checks (a registry call for an anchored release); `warm` +46k,
  `draw` +44k, `proveEquivocation` +41k, `reattest` +29k, `requestExit`
  +24k, `buyEscrowed` and `post` +11k. Skipping the release check when a
  weight does not change would save most of the 30k but needs a flag on
  every sync; it is left for a version that frees bond bytes.
- Residual: a release refuted in the registry keeps its machines in the
  count until each is pruned. An exit after a draw seed is public can turn
  that draw short (a refund, no seat moved); the exiting bond stays held
  for 21 days.

## The token the set holds

Every burn calls `burn` on the final $NOX, so a burn that reverted would
stop the flow it is in (verdicts, juror pay, slashing, unlock). Read on a
fork of mainnet at block 26,578,595, nothing sent: the proxy
`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` runs implementation
`0x961df76e76c4455fb7580a5e0330f03e4c07d409`, which matches the pinned
code hash (`final_ok`); the EIP-1967 admin slot is zero;
`upgradeToAndCall` and `grantRole` revert even from the project Safe;
`paused()` is false and the code holds no pause, unpause or blacklist
selector; a transfer to address zero is refused and `burn` lowers the
balance and the total supply by the amount
(`nox/vyper/tests/test_fork_burn.py`). The threat model records it.

## Steps, in order

Each step with its command and a checklist: [Deploying the NOX set on mainnet](mainnet-deploy.md).
1. Fix the configuration above and run the dossier on it. Keep its output
   with the commit it ran at.
2. Dry-run on a fork of mainnet at a recent block: `deploy_plan.plan()`
   with the configuration, against the forked chain, runs the three final
   checks of $NOX on chain (`final_ok`) and sends the thirteen transactions
   to the fork only. `nox/vyper/tools/devnet.py` does the same on the local
   dev chain.
3. Pin in the OS: a `MAINNET` slot for each contract in
   `userland/nonos_nox_config/src/deploy/mainnet.rs`, at its predicted
   address, with the dossier pin; the four `after deploy` contracts are
   pinned from `eth_getCode` once deployed, after checking that the code
   starts with the compiled runtime and that its immutables decode to the
   configured arguments and their deploy block time. The OS refuses any
   slot whose code is not pinned at build time (`all_read`), and the wallet and settle
   refuse other code at runtime.
4. Bytecode verification: anyone can recompute every hash above from the
   tree with the pinned compiler (`nox/vyper/compiler.lock`, vyper 0.4.3)
   and the configuration; the source and compiler settings go to a public
   verifier only after the deployment.
5. Deploy: only on the decision of row E-10, from the configured deployer,
   in the planned nonce order. Any address that differs from the dossier
   stops the deployment.

## Open

The dossier and its test make no network call. Every step that sends to
mainnet waits for the explicit decision of row E-10 taken at that time.

The fork dry run reads mainnet state and sends nothing:
`python3 -I nox/vyper/tools/fork_dry_run.py RPC_URL 26599999` ran at block
26,599,999, reading from mainnet.gateway.tenderly.co into a local
titanoboa EVM, with the stand-in configuration (devnet values, a fresh
deployer, no treasury): the final checks of $NOX passed against the live
token, the thirteen contracts landed at their planned addresses, and
`deploy_plan.self_check` passed. Each creation was measured as a
transaction of its own (review G1), under Prague rules; creation calls no
MODEXP, so Osaka prices it the same. Its output has sha256
`1e7494ae2de9d600dde75090d2459908b108d7a7098c1a30f4b7afb20bb2429c`.

| Order | Contract | Runtime bytes | Creation gas |
|---|---|---:|---:|
| 0 | NoxV4Openings | 10,644 | 2,347,388 |
| 1 | NoxV4Verifier | 19,834 | 4,327,588 |
| 2 | NoxQuoteCheck | 7,984 | 1,775,444 |
| 3 | NoxMachineBond | 23,713 | 5,195,283 |
| 4 | NoxWorkSettlement | 23,500 | 5,140,871 |
| 5 | NoxJury | 17,570 | 3,874,562 |
| 6 | NoxReleaseRegistry | 9,873 | 2,193,706 |
| 7 | NoxProofBounty | 14,578 | 3,217,666 |
| 8 | NoxDepositForwarder | 517 | 167,683 |
| 9 | NoxChunkEscrow | 13,738 | 3,033,105 |
| 10 | NoxListingRegistry | 2,443 | 581,694 |
| 11 | NoxProofAnchor | 587 | 180,520 |
| 12 | NoxEnrolment | 4,928 | 1,126,560 |

The thirteen creations take 33,162,070 gas in all; the run repeats with the mainnet
configuration. Each runtime is at most the EIP-170 limit of
24,576 bytes (NoxMachineBond is closest, 23,713 bytes, a margin of 863; NoxWorkSettlement
23,500, a margin of 1,076) and each creation is under the Osaka per-transaction gas cap of 2^24 =
16,777,216 (EIP-7825; the largest, NoxMachineBond, takes 5,195,283);
`nox/vyper/tests/test_mainnet_dossier.py` asserts both for every
contract and prints each margin.

The storage of a deployment is fixed at its first deploy: the challenge
counters of reviews R2 and S1 add a mapping that moves later slots (in
the Solidity reference registry, `credit` moves from slot 10 to 11). That
holds for a fresh deployment only, which is the only kind the set has: no
contract upgrades.

- The mainnet configuration values.
- The fork dry run with the mainnet configuration (done with the stand-in
  configuration at block 26,586,733).
- The four `after deploy` pins, read once deployed.
- The eligible machine minimum and the draw weight cap in the contracts
  (owner decision: fully autonomous, 25 by constant; unit J2).
