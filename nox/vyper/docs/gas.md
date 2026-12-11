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
| NoxMachineBond | `register` | 513,457 | 0 | 542,669 |
| NoxMachineBond | `topUpBond` | 95,202 | 9,600 | 107,378 |
| NoxMachineBond | `warm` | 245,140 | 4,800 | 261,916 |
| NoxReleaseRegistry | `publish` | 113,375 | 0 | 135,975 |
| NoxReleaseRegistry | `attest` | 287,676 | 0 | 310,276 |
| NoxReleaseRegistry | `releaseLock` | 94,189 | 4,800 | 111,477 |
| NoxMachineBond | `reattest` | 227,909 | 0 | 255,557 |
| NoxWorkSettlement | `list` | 305,590 | 0 | 332,882 |
| NoxWorkSettlement | `buy` | 404,103 | 19,900 | 405,979 |
| NoxWorkSettlement | `withdraw_credit` | 48,808 | 4,800 | 65,440 |
| NoxWorkSettlement | `buyEscrowed` | 238,632 | 0 | 260,420 |
| NoxWorkSettlement | `confirm` | 92,196 | 9,600 | 104,160 |
| NoxWorkSettlement | `collect` | 143,496 | 9,600 | 155,472 |
| NoxWorkSettlement | `open` | 195,055 | 0 | 217,371 |
| NoxWorkSettlement | `topUp` | 54,495 | 0 | 76,271 |
| NoxWorkSettlement | `settle` | 129,565 | 0 | 154,769 |
| NoxWorkSettlement | `close` | 74,427 | 4,800 | 91,191 |
| NoxWorkSettlement | `post` | 284,080 | 9,600 | 296,620 |
| NoxWorkSettlement | `claimBounty` | 170,435 | 0 | 195,863 |
| NoxWorkSettlement | `openVault` | 362,390 | 0 | 384,978 |
| NoxJury | `draw` | 855,385 | 0 | 876,961 |
| NoxJury | `commitVote` | 89,296 | 0 | 111,896 |
| NoxJury | `revealVote` | 109,839 | 0 | 132,579 |
| NoxJury | `resolve` | 298,671 | 0 | 320,247 |
| NoxJury | `finalize` | 941,984 | 52,800 | 910,760 |
| NoxReleaseRegistry | `challenge` | 467,074 | 9,600 | 479,562 |
| NoxMachineBond | `proveEquivocation` | 334,769 | 9,600 | 354,021 |
| NoxMachineBond | `withdrawCredit` | 48,808 | 9,600 | 60,640 |
| NoxMachineBond | `claimRewards` | 102,964 | 0 | 124,540 |
| NoxMachineBond | `requestExit` | 223,798 | 9,600 | 235,774 |
| NoxMachineBond | `withdrawBond` | 60,116 | 4,800 | 76,892 |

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
