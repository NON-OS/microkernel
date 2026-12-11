# NOX contracts: gas per call

This page gives the gas of every call a holder, buyer, creator, machine
operator, juror or challenger sends to the NOX contracts.
`tests/test_gas_table.py` measured each figure on the contracts as
deployed together, in one scenario that registers ten machines, attests a
release, sells and escrows a listing, runs a pay-per-use channel, judges a
bounty with a jury, challenges a release, slashes a machine and exits
another. Token transfers inside these calls are those of a plain ERC-20
(the test token); on $NOX each costs more.

Each call is measured as its own transaction: earlier writes are committed
first, so a slot first write costs what it does on chain (EIP-2200), and
every address and slot starts cold (EIP-2929).

- **Execution** is the gas the call uses before its refund.
- **Refund** is what clearing storage earns back (EIP-3529).
- **Transaction** is what the sender is charged: 21,000, the calldata at 16
  gas per non-zero byte and 4 per zero byte (EIP-2028), and the execution,
  less the refund capped at a fifth of that sum. EIP-7623 calldata floor
  and access lists are not applied.

Where a call repeats in the scenario, the table shows its first occurrence.
The cost of a call depends on state: a first write to a slot costs more than a
later one. The figures are those of this scenario, not bounds.

| Contract | Call | Execution | Refund | Transaction |
|---|---|---:|---:|---:|
| NoxMachineBond | `register` | 464,408 | 0 | 495,972 |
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

The test fails when any figure moves, until the table is regenerated:

```sh
cd nox/vyper
NOX_WRITE_GAS=1 python3 -m pytest -q -p no:cacheprovider tests/test_gas_table.py
```

The gas of the STARK verifier, which no user pays for in a funds path, is in
`README.md` (`test_v4_verifier.py`): 14,302,344 for a 115,024-byte proof,
calldata excluded.
