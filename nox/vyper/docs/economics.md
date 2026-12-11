# NOX contracts: economics

This page lists where NOX moves in the contract set, who pays, who is
paid, and which numbers are fixed in code or set once at deployment. No
number on this page can change after deployment: none has a setter.

## Supply

The supply of NOX v2 is the total supply of the old token at the snapshot block. All
of it is created once, to `NoxClaim`, and is never minted or burned again.
The supply must be below `2^61 · 10^9` base units: at 18 decimals, about
2.3 billion NOX. `NoxToken` refuses any larger supply at construction.

The supply of the old token today fits with room to spare. `totalSupply()` of
`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` at Ethereum mainnet block
26,571,166 is 795,461,437,198,953,677,663,408,004 base units with 18
decimals: about 795.46 million NOX. In units of 10^9 base units that is
a 60-bit number, and the bound is about 2.9 times the supply. The figure
that counts is the supply at the snapshot block. The Safe of the old token can
change it before then, and the snapshot tool and `NoxToken` refuse it if
it reaches the bound.
Each snapshot holder claims their own balance once. What is never claimed
stays in the claim contract permanently: there is no sweep. v2 credited to
a contract (an AMM pair, a burn address, a bridge) can be claimed only to
that contract, so part of the supply may never circulate. The snapshot
tool lists each such holder for the deployer. The supply of
v2 in circulation is therefore the amount claimed so far.

## Fees on work

Every payment through the settlement carries a 10% fee:

| Part of the fee | Share | To |
|---|---|---|
| work pool | 50% | bonded machines, by verified work |
| creator pool | 20% | creators, by verified install |
| team | 30% | one address fixed at deployment, which only receives |

The seller is paid the other 90%. The parts are computed by `fee_split.vy`
and proved in `Fee.lean`: they sum to the fee, and each stays within its
bounds for every amount. The halmos check `check_split_is_lean_parts`
confirms the compiled code against the same model. Pools are claimed in
weekly epochs. The held funds of the settlement are capped: the cap starts at a
deployment value and doubles each whole year, up to a ceiling.

## Machine bond

| Number | Value | Set |
|---|---|---|
| minimum bond | deployment parameter | once |
| cap on all bond | `min(ceiling, start · 2^years)` | start and ceiling once; growth by time |
| exit delay | 21 days | constant |
| draw warm-up | 7 days | constant |
| genesis period | 180 days | constant |
| jury seat lock | minimum bond / 10 | follows the minimum bond |
| appeal deposit | 5 seat locks | constant |

**Slash.** A proven equivocation or contradiction takes the whole bond.
Half goes to the prover. The other half is shared over all active bond in
proportion to bond: each bonded machine gains, by the same proportion, what
a dishonest one loses. When no bond is active, the share goes to the
treasury.

**Forfeit.** A juror in the minority forfeits up to its seat lock from free
bond. The total is shared equally among the jurors who voted with the
majority, and any remainder over active bond.

**Rewards.** Slash shares accrue per unit of bond, at 10^18 precision. A
share is set aside rounded up, never above its pot. The debt of a machine is
rounded up, and its harvest rounded down. Rounding can leave a few wei
carried to the next distribution, but it never pays out more than was
set aside (`Reward.lean`).

## Release registry

The registry jury fee and stake are deployment parameters. Anchoring a
release is open to anyone. Attesters are bonded machines that rebuilt the
release, at most nine per release. Once three attesters' 7-day windows
pass unchallenged, or a jury upholds the release, it counts as reproduced.
A challenger pays the jury fee and the stake:

| Outcome | Stake | Jury fee | Attesters |
|---|---|---|---|
| reproduces (challenge fails) | to the attesters' owners | to the winning jurors | kept |
| does not reproduce | back to the challenger | to the winning jurors | slashed through the bond, half of each bond to the challenger |
| jury fails to decide | back to the challenger | back to the challenger | kept |

## Gas

The gas of every call a user, operator, juror or challenger sends, each
measured as its own transaction on the deployed set, is in `gas.md` and
held there by `tests/test_gas_table.py`. The figures below are the
those of verifier.

The figures below were measured on the test EVM, with calldata excluded
unless stated:

| Call | Gas |
|---|---|
| v4 proof verification, 115,024-byte proof | 14,302,344; calldata adds 1.90M at 16 per byte |
| BLAKE3 of the kernel 126-byte v4 binding | about 153,000 |
| Merkle opening, per node | about 1,000 |

Verification is open to any caller, and nothing in the set pays on it.
Registration and re-attestation each run one P-256 verification
(EIP-7951) and one BLAKE3 binding. Machine operators send their own
transactions: no relayer exists and no gas is sponsored.
