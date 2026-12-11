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
| NoxMachineBond | `register` | 464,436 | 0 | 496,000 |
| NoxMachineBond | `topUpBond` | 88,038 | 9,600 | 100,214 |
| NoxMachineBond | `warm` | 140,071 | 4,800 | 156,847 |
| NoxReleaseRegistry | `publish` | 113,375 | 0 | 135,975 |
| NoxReleaseRegistry | `attest` | 249,810 | 0 | 272,410 |
| NoxReleaseRegistry | `releaseLock` | 48,197 | 4,800 | 65,485 |
| NoxMachineBond | `reattest` | 198,799 | 0 | 226,447 |
| NoxWorkSettlement | `list` | 281,476 | 0 | 308,768 |
| NoxWorkSettlement | `buy` | 404,034 | 19,900 | 405,910 |
| NoxWorkSettlement | `withdraw_credit` | 48,773 | 4,800 | 65,405 |
| NoxWorkSettlement | `buyEscrowed` | 227,685 | 0 | 249,473 |
| NoxWorkSettlement | `confirm` | 92,163 | 9,600 | 104,139 |
| NoxWorkSettlement | `collect` | 143,463 | 9,600 | 155,427 |
| NoxWorkSettlement | `open` | 195,020 | 0 | 217,336 |
| NoxWorkSettlement | `topUp` | 54,424 | 0 | 76,212 |
| NoxWorkSettlement | `settle` | 129,484 | 0 | 154,712 |
| NoxWorkSettlement | `close` | 74,391 | 4,800 | 91,167 |
| NoxWorkSettlement | `post` | 273,145 | 9,600 | 285,685 |
| NoxWorkSettlement | `claimBounty` | 146,293 | 0 | 171,757 |
| NoxWorkSettlement | `openVault` | 317,786 | 0 | 340,386 |
| NoxJury | `draw` | 611,574 | 0 | 633,138 |
| NoxJury | `commitVote` | 89,321 | 0 | 111,897 |
| NoxJury | `revealVote` | 109,864 | 0 | 132,580 |
| NoxJury | `resolve` | 298,681 | 0 | 320,245 |
| NoxJury | `finalize` | 617,214 | 52,800 | 585,978 |
| NoxReleaseRegistry | `challenge` | 401,878 | 9,600 | 414,366 |
| NoxMachineBond | `proveEquivocation` | 275,844 | 4,800 | 299,896 |
| NoxMachineBond | `withdrawCredit` | 48,775 | 9,600 | 60,607 |
| NoxMachineBond | `claimRewards` | 102,966 | 0 | 124,542 |
| NoxMachineBond | `requestExit` | 181,525 | 9,600 | 193,501 |
| NoxMachineBond | `withdrawBond` | 49,638 | 4,800 | 66,414 |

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
