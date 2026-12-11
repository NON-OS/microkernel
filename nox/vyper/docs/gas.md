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
first, so a slot first write costs what it does on chain (EIP-2200), and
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
| NoxMachineBond | `register` | 490,908 | 0 | 522,972 |
| NoxMachineBond | `topUpBond` | 95,169 | 9,600 | 107,345 |
| NoxMachineBond | `warm` | 245,071 | 4,800 | 261,847 |
| NoxReleaseRegistry | `publish` | 113,375 | 0 | 135,975 |
| NoxReleaseRegistry | `attest` | 287,595 | 0 | 310,195 |
| NoxReleaseRegistry | `releaseLock` | 94,108 | 4,800 | 111,396 |
| NoxMachineBond | `reattest` | 227,876 | 0 | 255,524 |
| NoxWorkSettlement | `list` | 305,299 | 0 | 332,591 |
| NoxWorkSettlement | `buy` | 404,067 | 19,900 | 405,943 |
| NoxWorkSettlement | `withdraw_credit` | 48,808 | 4,800 | 65,440 |
| NoxWorkSettlement | `buyEscrowed` | 238,596 | 0 | 260,384 |
| NoxWorkSettlement | `confirm` | 92,163 | 9,600 | 104,127 |
| NoxWorkSettlement | `collect` | 143,463 | 9,600 | 155,439 |
| NoxWorkSettlement | `open` | 195,055 | 0 | 217,371 |
| NoxWorkSettlement | `topUp` | 54,459 | 0 | 76,235 |
| NoxWorkSettlement | `settle` | 129,484 | 0 | 154,688 |
| NoxWorkSettlement | `close` | 74,391 | 4,800 | 91,155 |
| NoxWorkSettlement | `post` | 284,008 | 9,600 | 296,548 |
| NoxWorkSettlement | `claimBounty` | 170,118 | 0 | 195,546 |
| NoxWorkSettlement | `openVault` | 362,321 | 0 | 384,909 |
| NoxJury | `draw` | 854,635 | 0 | 876,211 |
| NoxJury | `commitVote` | 89,296 | 0 | 111,896 |
| NoxJury | `revealVote` | 109,839 | 0 | 132,579 |
| NoxJury | `resolve` | 298,671 | 0 | 320,247 |
| NoxJury | `finalize` | 941,237 | 52,800 | 910,013 |
| NoxReleaseRegistry | `challenge` | 467,074 | 9,600 | 479,562 |
| NoxMachineBond | `proveEquivocation` | 334,648 | 9,600 | 353,900 |
| NoxMachineBond | `withdrawCredit` | 48,808 | 9,600 | 60,640 |
| NoxMachineBond | `claimRewards` | 102,964 | 0 | 124,540 |
| NoxMachineBond | `requestExit` | 223,663 | 9,600 | 235,639 |
| NoxMachineBond | `withdrawBond` | 60,066 | 4,800 | 76,842 |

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
