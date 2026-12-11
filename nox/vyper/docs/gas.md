# Gas

This page gives the gas of every call a buyer, creator, machine operator,
juror or challenger sends to the set, and of the verifier and the
shielded pool. Every figure is measured on the EVM of titanoboa by the command
beside it.

## Calls on the deployed set

`tests/test_gas_table.py` deploys the bond, settlement, jury and registry
together and runs one scenario: ten machines register, a release is
attested, a listing is sold and an escrowed one confirmed and collected, a
pay-per-use channel runs, a bounty is judged by a jury, a release is
challenged, a machine is slashed and another exits. The token is the test
ERC-20 in `tests/harness/token.vy`; transfers of $NOX cost a different
amount.

Each call is measured as its own transaction: earlier writes are committed
first, so the first write to a slot costs what it does on chain (EIP-2200), and
every address and slot starts cold (EIP-2929).

| Column | Meaning |
|---|---|
| Execution | the gas the call uses before its refund |
| Refund | what clearing storage earns back (EIP-3529) |
| Transaction | 21,000, plus calldata at 16 gas per non-zero and 4 per zero byte (EIP-2028), plus execution, less the refund capped at a fifth of that sum; EIP-7623 calldata floor and access lists are not applied |

Where a call repeats in the scenario, the table shows its first
occurrence. The figures are those of this scenario, not bounds: a call
cost depends on state.

| Contract | Call | Execution | Refund | Transaction |
|---|---|---:|---:|---:|
| NoxMachineBond | `register` | 490,650 | 0 | 522,214 |
| NoxMachineBond | `topUpBond` | 90,440 | 9,600 | 102,616 |
| NoxMachineBond | `warm` | 147,377 | 4,800 | 164,153 |
| NoxReleaseRegistry | `publish` | 113,375 | 0 | 135,975 |
| NoxReleaseRegistry | `attest` | 276,673 | 0 | 299,273 |
| NoxReleaseRegistry | `releaseLock` | 79,167 | 4,800 | 96,455 |
| NoxMachineBond | `reattest` | 198,845 | 0 | 226,493 |
| NoxWorkSettlement | `list` | 294,381 | 0 | 321,673 |
| NoxWorkSettlement | `buy` | 404,069 | 19,900 | 405,945 |
| NoxWorkSettlement | `withdraw_credit` | 48,808 | 4,800 | 65,440 |
| NoxWorkSettlement | `buyEscrowed` | 227,720 | 0 | 249,508 |
| NoxWorkSettlement | `confirm` | 92,163 | 9,600 | 104,139 |
| NoxWorkSettlement | `collect` | 143,463 | 9,600 | 155,427 |
| NoxWorkSettlement | `open` | 195,055 | 0 | 217,371 |
| NoxWorkSettlement | `topUp` | 54,459 | 0 | 76,247 |
| NoxWorkSettlement | `settle` | 129,484 | 0 | 154,712 |
| NoxWorkSettlement | `close` | 74,391 | 4,800 | 91,167 |
| NoxWorkSettlement | `post` | 273,180 | 9,600 | 285,720 |
| NoxWorkSettlement | `claimBounty` | 159,198 | 0 | 184,662 |
| NoxWorkSettlement | `openVault` | 362,321 | 0 | 384,921 |
| NoxJury | `draw` | 857,414 | 0 | 878,978 |
| NoxJury | `commitVote` | 89,298 | 0 | 111,874 |
| NoxJury | `revealVote` | 109,864 | 0 | 132,580 |
| NoxJury | `resolve` | 298,704 | 0 | 320,268 |
| NoxJury | `finalize` | 827,096 | 52,800 | 795,860 |
| NoxReleaseRegistry | `challenge` | 456,268 | 9,600 | 468,756 |
| NoxMachineBond | `proveEquivocation` | 285,502 | 4,800 | 309,554 |
| NoxMachineBond | `withdrawCredit` | 48,810 | 9,600 | 60,642 |
| NoxMachineBond | `claimRewards` | 102,966 | 0 | 124,542 |
| NoxMachineBond | `requestExit` | 191,622 | 4,800 | 208,398 |
| NoxMachineBond | `withdrawBond` | 60,068 | 4,800 | 76,844 |

The test fails when any figure moves. The table is rewritten in place by:

```sh
cd nox/vyper
NOX_WRITE_GAS=1 python3 -m pytest -q -p no:cacheprovider tests/test_gas_table.py
```

## Verifier, quote binding and shielded pool

| Item | Gas | Command (from `nox/vyper`) |
|---|---:|---|
| `NoxV4Verifier.verify`, 115,024-byte proof, calldata excluded | 14,302,461 | `python3 -m pytest -q -s -p no:cacheprovider tests/test_v4_verifier.py -k gas` |
| calldata of that call | 118,804 bytes | the same command |
| BLAKE3 of the 126-byte quote binding | 93,121 | `python3 -m pytest -q -s -p no:cacheprovider tests/test_bond_blake3.py` |
| `NoxShieldPool.settle`, pool execution of one transfer, verifier excluded | 79,058 | `python3 -m pytest -q -s -p no:cacheprovider tests/test_shield_gas.py` |
| the same, a withdrawal to a new account | 113,488 | the same command |

The per-stage gas of the verifier (header, decoding, openings, transcript,
FRI, DEEP, composition) is printed by `python3 -m pytest -q -s -p
no:cacheprovider tests/test_v4_*.py`. `tests/test_shield_gas.py` also
prints the execution of the pool by part and whole transactions for a range of
proof sizes and verifier costs.
