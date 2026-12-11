# Private NOX transfers without a relayer: a design

This page is for whoever reviews the shielded pool before it is built, and for
the release rows it answers: E-7 (STARK proofs verified on chain), E-11 (no
relayer, and what a direct submitter reveals), SC-7 (soundness of on-chain
verification) and SC-9 (the soundness target), in `docs/release/0.9.4/`. It
fixes the statement each proof carries, the pool contract, the gas path and
aggregation, with the gas each costs as measured, and states the leaks and
limits that remain. No production code implements it yet. The pool figures
come from a Vyper prototype described in "How the figures were measured".
The final proof layer is not built yet, so its size and execution gas come
from a model, and every table marks them as such.

**No relayer, ever.** The pool never needs a third party. A user can always
submit their own transfer as a batch of one, at about 1.5M gas with the
the model of final layer ([proofs and gas](private-transfers/proofs.md)). Self-submission reveals the paying address
and everything public about it (E-11, [direct submission](private-transfers/other-paths.md)). Aggregators and
bundlers are optional and open to anyone, with no registration. They hold no
keys and cannot censor a user who submits alone. They cannot change, redirect
or take anything the proof binds: every byte of a transfer and the payee of
its tips. A transfer that goes through an aggregator or a bundler reveals no
address of those of the user. What remains is network timing, hidden by Tor or Nym,
and the public fields every transfer carries.

## The requirements

1. No trusted setup of any kind: no per-circuit ceremony, no universal SRS,
   not the Ethereum KZG ceremony. Every proof is hash-based and transparent.
2. No relayer, lander, sequencer or other operator is needed for any
   transfer, and none can be required later.
3. A target of under 600,000 gas per private transfer on Ethereum, intrinsic
   and calldata gas included, with the EIP-7623 calldata floor applied.
   [Proofs and gas](private-transfers/proofs.md) says exactly where it holds: per transfer, in batches of 4 to 6
   or more, with the modelled figures of the final layer.
4. No owner, pause, upgrade or setter; every parameter fixed at deployment,
   under the same rules as the NOX contracts in `nox/vyper`. Contracts in
   Vyper only.
5. At least 100 provable bits in every proof layer, commit phase counted.

## Where things stand

The production pool on Sepolia verifies a 37-limb STARK of about 95 KB per
spend. Its spends reach the chain through landers, Tor onion services that
take a fee and submit the transaction, and its withdrawals pass an
`AmountPolicy` whose guardian can pause them for up to 14 days
(`userland/shield_core/src/net/pools.rs`, `policy_paused.rs`). Both are
operators, so it meets neither requirement 2 nor requirement 4.

The v4 verifier in `nox/vyper` checks a 115,024-byte STARK for 14,302,344 gas
of execution plus 118,804 calldata bytes, at 80 provable bits (SC-7). A
transparent proof can be verified for far less only if it is built for the
EVM, and even then it stays large on the wire.

## The design, by page

- [Proofs and gas](private-transfers/proofs.md): transparent recursion
  settled in batches; the record, its digest and the batch digest; why one
  transfer cannot meet 600,000 alone; the gas per transfer at each batch
  size, measured on the pool with the model of the final layer; what was ruled
  out.
- [The bundler path](private-transfers/bundler-path.md): the pool as its own
  ERC-4337 account; what validation and execution each write; the gas
  reserve; the invariant that the execution of a validated operation cannot fail,
  and the floor that holds it; the 500,000 validation cap.
- [Aggregation and direct submission](private-transfers/other-paths.md):
  permissionless aggregation, direct submission and what it reveals (E-11),
  what every path still reveals, and liveness.
- [Notes, nullifiers and the tree](private-transfers/notes.md): the hash,
  keys, notes, values and units, nullifiers, the relation, the tree, double
  spend and front-running, and what Lean proves.
- [No admin, and how the figures were measured](private-transfers/admin-and-measurement.md).

## Remaining risks

| Id | Risk | Bound or mitigation |
|---|---|---|
| R-1 | A lone transfer costs 1.5M to 3.2M gas | aggregation: under 600,000 per transfer from N = 4 to 6, with the model of the final layer at ±30% |
| R-2 | No public bundler carries the pool until the verifier fits the 500,000 validation cap | the verifier budget handed to NON-OS/STARKs; paths 2 and 3 meanwhile |
| R-3 | Aggregators are optional, so a quiet pool has none | the user proves N = 1 alone; the cost is R-1 |
| R-4 | Proposals to raise the calldata floor further would raise every figure here | proof size is the lever; tracked with the final layer |
| R-5 | A relation, proof layer or pool bug cannot be patched | audits (E-10), differential vectors, the Lean model; a new pool otherwise |
| R-6 | Network and timing correlation | Tor or Nym, wallet delays, the deadline grid |
| R-7 | Bundler throttling after double-spend races | paths 2 and 3 |
| R-8 | A fork reprices gas beyond the margin of the execution floor, so an execution can fail and lock a note out of the bundler path | the floor 10% margin; the note stays spendable by paths 2 and 3; the reserve pays at most once per operation |

## Building it

One concern per commit, each with tests:

1. The relation and record format in Rust, with a Python model and test
   vectors handed to NON-OS/STARKs.
2. In NON-OS/STARKs, which owns them: the transfer AIR, aggregation and the
   final layer with its Vyper verifier, within the budget above.
3. The pool in Vyper, in modules of about 125 lines: account, records, tree,
   nullifiers, reserve, payouts. With `test_shield_gas.py`, invariant
   fuzzing, and the privilege and reentrancy checks.
4. The Lean statements in [notes, nullifiers and the tree](private-transfers/notes.md).
5. A local-fork end-to-end test: deposit, a batch by an aggregator, a lone
   transfer, and a withdrawal to an address with no ETH, with gas recorded
   against the tables above. The Sepolia transactions are prepared as a
   script and tested on the fork; deploying and sending them is the
   the decision of the deployer.
