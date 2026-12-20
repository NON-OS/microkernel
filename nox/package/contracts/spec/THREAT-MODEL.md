# Threat model

Written from the side of the attacker. Each attack names who makes it, what it
tries, what in the code stops it, the tests that show it, and what is left.
Each test is under `test/`; `forge test --match-test <name>` runs it, and
`nox/package/contracts/tools/named_tests.py` fails if a test named here does not exist.

## Assets

- NOX held by the contracts: bonds, escrow, channels, bounties, pools,
  dispute and appeal deposits, credit.
- The integrity of a bond: a slash or forfeit follows proven lying or a
  seat not kept, and nothing else.
- The secrecy of a bounty tests until judging.
- The fairness of a jury draw and its verdict.

## Attackers

| Id | Attacker | Can |
|---|---|---|
| A1 | Buyer, poster, challenger, appellant | any call, any amount, many addresses |
| A2 | Seller machine | a registered TPM; may run modified software after attesting |
| A3 | Juror machines | drawn by chance; may collude or take bribes |
| A4 | Block proposer | orders transactions; may withhold a block |
| A5 | Software TPM | produces a valid quote outside a hardware TPM |
| A6 | Token Safe | at implementation `0x961df76e76c4455fb7580A5E0330F03e4C07d409`, only lowers the 0% buy and 3% sell tax on the listed pair |
| A7 | Timelock | publishes and revokes releases, sets fees, minimum bond and caps, unpauses |
| A8 | Guardian | pauses inflows, revokes releases |
| A9 | Capital | flash loans, borrowed or briefly held NOX |

## Parts

- [Attacks X1 to X5: Sybil machines, quotes, flash bonds, jury capture, seed grinding](THREAT-MODEL-ADMISSION.md)
- [Attacks X6 to X9: modified software, hidden-test leaks, front-running, dispute griefing](THREAT-MODEL-CONDUCT.md)
- [Attacks X10 to X15: held funds](THREAT-MODEL-FUNDS.md)

## Out of scope

- The $NOX token and its Safe.
- The OS-side capsules (`capsule_payment`, `capsule_nox_settle`).
- Confidentiality of a seller inputs against its own operator.
- RPC linkability (`userland/capsule_nox_settle/README.md`).
