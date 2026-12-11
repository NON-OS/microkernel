# NOX contracts: gas per call

This page gives the gas of every call a holder, buyer, creator, machine
operator, juror or challenger sends to the NOX contracts.
`tests/test_gas_table.py` measured each figure on the contracts as
deployed together, in one scenario that registers ten machines, attests a
release, sells and escrows a listing, runs a pay-per-use channel, judges a
bounty with a jury, challenges a release, slashes a machine, exits another,
and claims and moves NOX v2.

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
| NoxMachineBond | `register` | 464,385 | 0 | 495,949 |
| NoxMachineBond | `topUpBond` | 88,015 | 9,600 | 100,191 |
| NoxMachineBond | `warm` | 140,071 | 4,800 | 156,847 |
| NoxReleaseRegistry | `publish` | 113,375 | 0 | 135,975 |
| NoxReleaseRegistry | `attest` | 249,810 | 0 | 272,410 |
| NoxReleaseRegistry | `releaseLock` | 48,197 | 4,800 | 65,485 |
| NoxMachineBond | `reattest` | 198,799 | 0 | 226,447 |
| NoxWorkSettlement | `list` | 281,476 | 0 | 308,768 |
| NoxWorkSettlement | `buy` | 404,011 | 19,900 | 405,887 |
| NoxWorkSettlement | `withdraw_credit` | 48,773 | 4,800 | 65,405 |
| NoxWorkSettlement | `buyEscrowed` | 227,662 | 0 | 249,450 |
| NoxWorkSettlement | `confirm` | 92,163 | 9,600 | 104,139 |
| NoxWorkSettlement | `collect` | 143,463 | 9,600 | 155,427 |
| NoxWorkSettlement | `open` | 194,997 | 0 | 217,313 |
| NoxWorkSettlement | `topUp` | 54,401 | 0 | 76,189 |
| NoxWorkSettlement | `settle` | 129,484 | 0 | 154,712 |
| NoxWorkSettlement | `close` | 74,391 | 4,800 | 91,167 |
| NoxWorkSettlement | `post` | 273,122 | 9,600 | 285,662 |
| NoxWorkSettlement | `claimBounty` | 146,293 | 0 | 171,757 |
| NoxWorkSettlement | `openVault` | 364,323 | 0 | 386,923 |
| NoxJury | `draw` | 611,574 | 0 | 633,138 |
| NoxJury | `commitVote` | 89,321 | 0 | 111,897 |
| NoxJury | `revealVote` | 109,864 | 0 | 132,580 |
| NoxJury | `resolve` | 298,681 | 0 | 320,245 |
| NoxJury | `finalize` | 617,214 | 52,800 | 585,978 |
| NoxReleaseRegistry | `challenge` | 448,175 | 9,600 | 460,663 |
| NoxMachineBond | `proveEquivocation` | 275,844 | 4,800 | 299,896 |
| NoxMachineBond | `withdrawCredit` | 48,775 | 9,600 | 60,607 |
| NoxMachineBond | `claimRewards` | 102,966 | 0 | 124,542 |
| NoxMachineBond | `requestExit` | 181,525 | 9,600 | 193,501 |
| NoxMachineBond | `withdrawBond` | 49,638 | 4,800 | 66,414 |
| NoxClaim | `claim` | 79,814 | 0 | 103,274 |
| NoxToken | `transfer` | 29,403 | 0 | 51,035 |
| NoxToken | `approve` | 24,218 | 0 | 45,850 |
| NoxToken | `transferFrom` | 17,696 | 4,800 | 34,896 |

The test fails when any figure moves, until the table is regenerated:

```sh
cd nox/vyper
NOX_WRITE_GAS=1 python3 -m pytest -q -p no:cacheprovider tests/test_gas_table.py
```

The gas of the STARK verifier, which no user pays for in a funds path, is in
`README.md` (`test_v4_verifier.py`): 14,302,344 for a 115,024-byte proof,
calldata excluded.
