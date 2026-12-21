# Mainnet dossier: parameters and the machine minimum

The parameters of the NOX set, and the owner decision on the eligible machine minimum.

## Parameters of the set

No contract has an owner, admin, pause, setter or upgrade path
(`nox/vyper/tests/test_autonomy.py`, [test_no_privileged_function_in_any_abi](../../nox/vyper/tests/test_autonomy.py#L90 "test_no_privileged_function_in_any_abi")). Every parameter is one of three
kinds: a constant in the source (the same in every deployment), an
immutable the constructor fixes from the configuration of [the inputs](mainnet-dossier.md#inputs-the-deployment-needs), or a
schedule that starts at the deploy block and moves by a fixed rule.

| Parameter | Kind | Value |
|---|---|---|
| fee on every settlement | constant | 10% of the amount; of it 30% team (pending owner decision), 20% creators pool, 50% work pool (working machines by fee, winning jurors by verdict); [FEE_DIVISOR](../../nox/vyper/src/fee_split.vy#L16 "FEE_DIVISOR"), [parts](../../nox/vyper/src/fee_split.vy#L34 "parts") |
| bond warm-up, exit delay | constant | 7 days, 21 days ([WARMUP](../../nox/vyper/src/bond_state.vy#L49 "WARMUP"), [EXIT_DELAY](../../nox/vyper/src/bond_state.vy#L47 "EXIT_DELAY")) |
| genesis period | constant, from deploy | 180 days ([GENESIS_PERIOD](../../nox/vyper/src/bond_state.vy#L56 "GENESIS_PERIOD")) |
| seat lock | immutable rule | `minBond / 10` ([seatLock](../../nox/vyper/src/NoxMachineBond.vy#L329 "minBond")) |
| draw epoch | constant | 7,200 blocks (review J1, [EPOCH_BLOCKS](../../nox/vyper/src/bond_draw.vy#L28 "EPOCH_BLOCKS")); a weight change counts from the next epoch, so warm-up is up to one day longer and an exiting machine stays in the tree up to one day, skipped as inactive |
| jury | constant | 5 seats, majority 3, 64 tries, draw delay 5 blocks, commit, reveal and appeal 2 days each, appeal deposit 5 seat locks ([jury_state.vy](../../nox/vyper/src/jury_state.vy#L17 "SIZE") to [APPEAL_SEATS](../../nox/vyper/src/jury_state.vy#L30 "APPEAL_SEATS")) |
| release registry | constant | quorum 3, window 7 days, at most 9 attesters ([registry_state.vy](../../nox/vyper/src/registry_state.vy#L20 "WINDOW") to [QUORUM](../../nox/vyper/src/registry_state.vy#L24 "QUORUM")) |
| escrow | constant | delivery at most 7 days after funding, dispute window 3 days ([MAX_DELIVERY_S](../../nox/vyper/src/NoxChunkEscrow.vy#L61 "MAX_DELIVERY_S"), [DISPUTE_WINDOW_S](../../nox/vyper/src/NoxChunkEscrow.vy#L63 "DISPUTE_WINDOW_S")) |
| settlement | constant | escrowed order window 3 days, channel grace 1 day, 64 vouchers a batch ([DELIVERY_WINDOW](../../nox/vyper/src/settle_orders.vy#L21 "DELIVERY_WINDOW"), [GRACE](../../nox/vyper/src/settle_channels.vy#L22 "GRACE"), [MAX_BATCH](../../nox/vyper/src/settle_channels.vy#L23 "MAX_BATCH")) |
| bounties | constant | at most 8 claims, reveal at least 1 day ([MAX_CLAIMS](../../nox/vyper/src/settle_bounties.vy#L28 "MAX_CLAIMS"), [REVEAL_MIN](../../nox/vyper/src/settle_bounties.vy#L29 "REVEAL_MIN")) |
| `minBond`, `team`, genesis releases | immutable | the configuration values of the inputs |
| burns | constant rule | a failed release jury burns its fee (review R1); the bond pot with no active bond, split and share remainders, and the fee of a failed jury on an unsealed bounty burn too (review T1); each with `burn` on $NOX, only for a non-zero amount, with an event |
| challenges | constant | each release claim and listing score takes up to 2^32 challenges, each on a jury of its own, one open at a time (reviews R2, S1) |
| jury fees, registry stake | immutable | the configuration values of the inputs |
| bond cap, settlement cap, escrow cap | schedule from the deploy block | `min(ceiling, start * 2^years)`: doubles each year to the ceiling ([_cap_at](../../nox/vyper/src/settle_ledger.vy#L55 "_cap_at")) |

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

- `DRAW_CAP_MULT = 6` ([bond_state.vy](../../nox/vyper/src/bond_state.vy#L362 "DRAW_CAP_MULT")): the draw weight of a machine is its warmed bond up
  to 6 x `minBond`. Bond above that still backs slashing and its reward
  share; it adds no draw weight.
- A machine is counted, and has draw weight, only while it is active, its
  free bond covers the seat lock, its warmed bond is at least `minBond`
  and its latest release counts; every counted weight is then between
  `minBond` and 6 x `minBond`.
- `drawCount()` ([NoxJury.vy](../../nox/vyper/src/NoxJury.vy#L76 "drawCount")): the machines with draw weight as the epoch began
  (review J1), less every one that lost it since, with the genesis
  release machines counted only while `GENESIS_PERIOD` lasts, so the end
  of that period drops them at once; a reattest off a genesis release
  is not a loss. The jury works the count out from words the bond stores. `prune(machineId)` ([NoxMachineBond.vy](../../nox/vyper/src/NoxMachineBond.vy#L355 "prune")), open to anyone,
  brings a machine on a release that stopped counting to zero; reattest
  and every draw that skips a machine do the same.
- `MIN_JURY_MACHINES = 25` ([NoxJury.vy](../../nox/vyper/src/NoxJury.vy#L60 "MIN_JURY_MACHINES")): `juryReady()` ([juryReady](../../nox/vyper/src/NoxJury.vy#L65 "juryReady")) is true while `drawCount()` is
  at least 25. Below that, new jury work is refused: escrowed buys, score
  challenges, release challenges and bounty posts that a jury judges. A
  dispute already open is not refused: if its draw cannot seat five, the
  jury fails into the refund path the contract already has.
- `MIN_DRAWABLE = 11` ([jury_draw.vy](../../nox/vyper/src/jury_draw.vy#L65 "MIN_DRAWABLE")): a draw seats only while `drawCount()` is at least
  its exclusions plus 11; otherwise it fails into the refund path.
- Bounds (`Formal/Nox/DrawCap.lean`): with 25 or more counted machines,
  no machine holds more than 6/(6+24) = 1/5 of the draw weight; with 11 or
  more machines a draw may seat, one capped machine holds at most
  6/(6+10) = 37.5% of their weight (`panel_floor`, [DrawCap.lean](../../formal/Formal/Nox/DrawCap.lean#L136 "panel_floor")), and the count the
  jury works out never exceeds the machines a draw can seat
  (`DrawCount.lean`, `count_bound`, [DrawCount.lean](../../formal/Formal/Nox/DrawCount.lean#L110 "count_bound")); five distinct seats
  still limit it to one seat of five.
- Size: the count words live in the bond and the arithmetic in the jury,
  which reads the genesis end from the bond at construction. Deployed
  code, immutables included: NoxMachineBond 23,592 B, 984 under EIP-170;
  NoxWorkSettlement 23,500 B, 1,076 under; NoxJury 19,660 B; all `codesize`.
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
