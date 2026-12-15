# Specification

What each operation of NoxMachineBond, NoxWorkSettlement and NoxJury does,
in the order the code checks and changes state. NoxReleaseRegistry and
NoxProofBounty are in [RELEASE-REGISTRY.md](RELEASE-REGISTRY.md) and
[PROOF-BOUNTY.md](PROOF-BOUNTY.md); registration quotes and releases are in
[TPM-QUOTE.md](TPM-QUOTE.md). The wire formats (ids, Statements, Vouchers)
are in `abi/NOX_WORK_V1.md` and `abi/NOX_WORK_V1_2.md` at the repository
root; `nox/package/contracts/src/lib/Ids.sol` derives every id.

## Parameters

| Name | Value | Where | Changed by |
|---|---|---|---|
| `EXIT_DELAY` | 21 days | `bond/BondState.sol` | constant |
| `WARMUP` | 7 days | `bond/BondState.sol` | constant |
| `GRACE` | 1 day after channel expiry | `settlement/SettleState.sol` | constant |
| `EPOCH` | 7 days, counted from deployment (`genesis`) | `settlement/SettleState.sol` | constant |
| `DELIVERY_WINDOW` | 3 days | `settlement/SettleState.sol` | constant |
| `MAX_CLAIMS` | 8 per settlement bounty | `settlement/SettleState.sol` | constant |
| `MAX_FEE_BPS` | 1000 | `lib/FeeSplit.sol` | constant |
| `SIZE`, `MAJORITY` | 5 jurors, 3 votes | `jury/JuryState.sol` | constant |
| `MAX_TRIES`, `MAX_EXCLUDE` | 64 draw tries, 9 exclusions at open | `jury/JuryState.sol` | constant |
| `DRAW_DELAY` | 5 blocks | `jury/JuryState.sol` | constant |
| `COMMIT_WINDOW`, `REVEAL_WINDOW`, `APPEAL_WINDOW` | 2 days each | `jury/JuryState.sol` | constant |
| `APPEAL_SEATS` | 5 seat locks per appeal | `jury/JuryState.sol` | constant |
| `DrawTree.DEPTH` | 20, so at most 2^20 machine slots | `lib/DrawTree.sol` | constant |
| `minBond` | set at deployment, never 0 | bond | timelock |
| `cap` (bond) | ceiling on `totalBonded` | bond | timelock |
| `feeBps` | set at deployment, at most 1000 | settlement | timelock |
| `juryFee` (settlement) | set at deployment | settlement | timelock |
| `cap` (settlement) | ceiling on `held` | settlement | timelock |
| `seatLock()` | `minBond / 10` | bond | follows `minBond` |

Who may call the timelock and guardian functions is in
[GOVERNANCE.md](GOVERNANCE.md).

## Contracts

| Contract | Page |
|---|---|
| NoxMachineBond | [`SPEC-BOND.md`](SPEC-BOND.md) |
| NoxWorkSettlement | [`SPEC-SETTLEMENT.md`](SPEC-SETTLEMENT.md) |
| NoxJury | [`SPEC-JURY.md`](SPEC-JURY.md) |
