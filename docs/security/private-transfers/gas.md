# Private transfers: gas

[Private NOX transfers](../private-transfers.md) · the execution of the pool itself,
the whole transaction, and the end to end on a local node. Every figure is
measured on `NoxShieldPool` and pinned or printed by the test named with it;
none is modelled except where the verifier cost is stated as an input.
Each measured call starts with empty access sets ([`tests/gas_fresh.py`](../../../nox/vyper/tests/gas_fresh.py#L26-L28 "fresh"),
review G1), as a real transaction does; before G1 the accounts and slots a
deploy or setup had touched counted as warm, and the figures read low by
2,500 per cold account and 2,000 per cold slot.

## The budget

A transaction pays `max(21000 + 16·nz + 4·z + E_total, 21000 + 40·nz +
10·z)` gas by EIP-7623, where `nz` and `z` are its nonzero and zero
calldata bytes. Proof bytes are almost all nonzero. The record is 1,506
bytes ([`RECORD`](../../../nox/vyper/src/shield_record.vy#L19 "RECORD")) and the proof at most 16,384
([`PROOF_MAX`](../../../nox/vyper/src/NoxShieldPool.vy#L39 "PROOF_MAX")), so the proof size and the verifier
execution, which NON-OS/STARKs sets, decide most of the total. The part of the pool is E.

The floor term alone puts a bound on size: under 600,000 needs proof and
record together under about 14.4 KB. NON-OS/STARKs measures its
single-transfer proof at 52 to 78 KB today and puts its floor, with every
byte lever, at 25 to 30 KB: 1,105,240 to 1,310,040 gas of calldata floor
alone with the record, before any execution. The 600,000 target is not
reachable at those sizes; that is arithmetic, and what to trade for it is
a release decision (risk G-1 in [risks](risks.md)).

## The execution of the pool E

Steady state (the ring slot already written), a stand-in verifier that
accepts anything, its own cost subtracted (`tests/test_shield_gas.py`,
[`test_pool_execution_in_total_and_by_part`](../../../nox/vyper/tests/test_shield_gas.py#L73 "test_pool_execution_in_total_and_by_part"), which fails above each cap,
[`PARTS`](../../../nox/vyper/tests/test_shield_gas.py#L33-L43 "PARTS")):

| | Gas | Cap in the test |
|---|---:|---:|
| E, one transfer | 87,158 | 90,000 |
| E, a withdrawal whose payout creates an account | 121,588 | 125,000 |
| nullifier writes (two fresh slots) | 40,140 | 41,000 |
| public words (66, filled in place) | 13,976 | 15,000 |
| verifier call | 9,059 | 10,000 |
| ring write and count | 8,067 | 9,000 |
| event | 1,729 | 2,000 |

The rest is decoding the packed header (unrolled: a loop over its offset
table costs about 5,000 more), checks and memory; the declared 16 KB proof maximum
costs about 9,000 of it, since Vyper pays memory gas for an argument
declared size. During the first 8 of the pool,192 transfers each ring slot is
written for the first time, about 20,000 more.

Two fresh nullifier slots are the floor: each costs about 20,000 to write
from zero to nonzero. Merging two notes in one transfer needs two inputs, so
two nullifiers.

## The whole transaction

One transfer, the pool in steady state, a stand-in verifier that burns a
fixed execution, random proof bytes of the stated size
([`test_whole_transaction`](../../../nox/vyper/tests/test_shield_gas.py#L98 "test_whole_transaction")):

| Proof | Verifier 250,000 | 350,000 | 450,000 |
|---:|---:|---:|---:|
| 8 KB | 538,864 | 638,734 | 738,847 |
| 12 KB | 605,789 | 705,839 | 805,988 |
| 16 KB | 734,820 | 773,043 | 872,793 |

Under 600,000 needs a proof of about 11.5 KB or less with a verifier of
about 250,000 or less. The test asserts that 8 KB at 250,000 is under and 16 KB at
450,000 is over ([asserts](../../../nox/vyper/tests/test_shield_gas.py#L113-L115 "600_000")). NON-OS/STARKs' first measured final-layer verifier (format
8, 13 queries, 4-ary trees) was 1.02M execution with a 56.8 KB proof; its
targets are set by this table.

## End to end on a local node

[`tests/test_shield_fork.py`](../../../nox/vyper/tests/test_shield_fork.py#L59 "test_lone_transfer_end_to_end") spawns anvil (Prague) on localhost, deploys a
plain ERC-20 with $NOX supply and the pool, and sends signed transactions
over JSON-RPC. A fresh pool (every ring slot new), the stand-in verifier, a
32-byte proof. The node runs Prague, which prices MODEXP below Osaka; the
pool calls no MODEXP, so these receipts hold on Osaka, but the budget is the
table above:

| Transaction | Gas |
|---|---:|
| deposit ETH | 172,365 |
| deposit NOX | 190,739 |
| private transfer | 159,340 |
| withdraw ETH to an empty address | 192,022 |
| withdraw NOX to an empty address | 190,157 |

The same kit runs against a node already running on this machine when
`NOX_SHIELD_NODE=http://127.0.0.1:PORT` names it, such as the devnet node
after `nox/vyper/tools/devnet.py`, which a development image reads as Local
dev chain (`nox/vyper/docs/operations.md`). Only a node at 127.0.0.1 is
taken ([refusal](../../../nox/vyper/tests/shield_node.py#L89-L90 "127.0.0.1")). The kit then deploys its own token and pool there from the first
anvil account; the devnet deployment itself names no shield pool.
