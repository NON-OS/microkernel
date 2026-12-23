# Private NOX transfers without a relayer

This page and the pages under `private-transfers/` are for whoever reviews
or audits the shielded pool, and for the release rows it answers: E-7 (STARK
proofs verified on chain), E-11 (no relayer, and what a submitter reveals),
SC-7 (soundness of on-chain verification) and SC-9 (the soundness target),
in `docs/release/0.9.4/`.

The pool of this page is [`nox/vyper/src/NoxShieldPool.vy`](../../nox/vyper/src/NoxShieldPool.vy#L59 "settle") and its modules,
a design that is not deployed. It is built and tested. The transfer proof and its verifier are written in
NON-OS/STARKs and are not yet built; until they are, the tests use a
stand-in verifier, and every figure that depends on the verifier says so.

**One transfer, one proof, one transaction.** the wallet of a user makes the
the proof of the transfer on the machine of the user. Any account then sends one
transaction that settles it: the user, or any other. No relayer,
operator, coordinator or trusted setup is needed, and none can be required
later. Whoever sends the transaction reveals only that account (see
[privacy](private-transfers/privacy.md)); the proof binds every byte the
transfer moves, so a sender cannot change, redirect or take anything.

## Requirements

1. No trusted setup of any kind. Every proof is hash-based and transparent.
2. No relayer, sequencer or other operator, ever.
3. A target of under 600,000 gas for the whole transaction of one transfer, by
   the EIP-7623 formula. It holds only when the final proof is about 11.5
   KB or less and its verifier executes in about 250,000 gas or less
   ([gas](private-transfers/gas.md)); NON-OS/STARKs is building to that.
4. No owner, pause, upgrade or setter; every parameter fixed at deployment.
   Contracts in Vyper only.
5. At least 100 provable bits in every proof layer, commit phase counted.

## Pages

- [Specification](private-transfers/spec.md): the record, the 66 public
  words, what `settle` checks and does, the root ring, events.
- [Notes and nullifiers](private-transfers/notes.md): keys, notes, values
  and units, nullifiers, the relation the proof enforces, the tree.
- [Lean](private-transfers/lean.md): what is proved, under which
  hypotheses, and what is not.
- [Gas](private-transfers/gas.md): the execution of the pool itself by part, the
  whole transaction by proof size and verifier cost, the anvil end to end;
  every figure tied to the test that measures it.
- [No one needed](private-transfers/independence.md): no role, server,
  operator or other user is required, each shown by a test.
- [Privacy](private-transfers/privacy.md): what each way of submitting
  reveals, and what no way reveals.
- [Threat model](private-transfers/threat-model.md): each party and what it
  can and cannot do.
- [No admin](private-transfers/admin.md): what is fixed at deployment and
  what that costs.
- [Audit scope](private-transfers/audit-scope.md): files, tests and tools.
- [Risks](private-transfers/risks.md): every remaining risk, numbered.
- [Future designs](private-transfers/future.md): batching and the ERC-4337
  path, not built, each with the requirement it would have to meet.

## Where things stand

The wallet of 0.9.4 pays through another pool: the depth 26 pool of
NON-OS/shielded-pool, on mainnet and pinned by the keccak-256 of its whole
runtime ([`MAINNET_SHIELD_POOL`](../../userland/nonos_nox_config/src/deploy/mainnet.rs#L32 "MAINNET_SHIELD_POOL")). It takes no
fee, pays relay and tip only to the account that sends the settle, and the
wallet reads its logs over Tor (`userland/shield_pool_wallet/README.md`,
`userland/capsule_shield/README.md`). A log a node returns is read or
refused before the pool core sees it: a payment of 1186 bytes, a record of
1506 bytes and at most four queue indices, every offset checked
([`PAYMENT`](../../userland/shield_pool_chain/src/pay.rs#L25 "PAYMENT"),
[`RECORD`](../../userland/shield_pool_chain/src/transfer.rs#L25 "RECORD"),
[`IDX`](../../userland/shield_pool_chain/src/transfer.rs#L27 "IDX")); one hour of fuzz, corpus in
`userland/shield_pool_chain/fuzz/corpus/logs`.

No release has the older Shield pool on Sepolia: its address, its landers and
its requests are in development images alone
([`SEPOLIA_SHIELD`](../../userland/nonos_nox_config/src/deploy/sepolia.rs#L24 "SEPOLIA_SHIELD")), and the service of a release refuses
each of those requests
([`NOT_IN_A_RELEASE`](../../userland/capsule_shield/src/dispatch.rs#L30 "NOT_IN_A_RELEASE")). That pool verifies a 37-limb STARK of about 95 KB per
spend, reaches the chain through landers (Tor onion services that submit
for a fee) and passes withdrawals through an `AmountPolicy` whose guardian
can pause them for up to 14 days (`userland/shield_core/src/net/pools.rs`,
`policy_paused.rs`). Both are operators; the design of this page has neither.
