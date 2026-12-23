# Proposal: a NOX market for confined work

Status: proposal. Nothing here is built, deployed or scheduled.

## The idea in one paragraph

On most systems, "this program only touched what it said it would" is the promise of a vendor. On NØNOS it is
a fact the kernel enforces, records and can have a TPM sign. A boxed run is sealed into a 240-byte record
(`src/process/foreign/seal/record.rs`), an AgentProof receipt carries that record under a TPM quote of a
measured release kernel (`docs/agentproof/receipt.md`), a STARK can show that no call outside the declared
set succeeded without revealing what the program did (`userland/isolation_stark`), and a machine can prove
it is an enrolled NØNOS device without saying which one (`userland/capsule_prove`); the NOX contracts in
`nox/vyper` do not use it yet and identify each machine by its bond id and operator signatures (row E-7a). This proposal is a
market whose goods are work done under those guarantees: jobs run in a declared box with a receipt, time
on an attested host, and proofs. NOX settles them through the contract suite the project is already
redeploying.

## What already exists

The commerce plumbing is largely written. What it lacks is a product only NØNOS can offer.

| Piece | Where | State |
|---|---|---|
| Prefunded payment channels with cumulative vouchers, budgets and settle | `userland/capsule_payment`, `userland/nonos_nox_meter`, `userland/payment_proto` | Capsule written; no profile ships it |
| Escrow fair delivery: 1 KiB chunks, Merkle roots, encrypted delivery, key reveal, dispute | `userland/nonos_nox_chunks` | Library written, tested against independent derivations |
| Chain reads and broadcasts over Nym or Tor, never direct | `userland/capsule_nox_settle`, `userland/settle_proto` | Capsule written; no profile ships it |
| Pay-per-use entitlements and their broker | `userland/nonos_nox_license`, `userland/nonos_nox_broker` | Libraries only; no capsule links them |
| Contracts: Settlement, Escrow, ListingBond, ListingRegistry, ProofAnchor | `userland/nonos_nox_config` | Being redeployed from scratch; every address is `None` today |
| Price units: install, proof, call, second, byte | `userland/nonos_nox_config` | Defined |
| NOX Shield shielded payments | `userland/capsule_shield`, `userland/shield_pool_wallet`, `userland/shield_core` | The depth 26 pool on mainnet, pinned in `userland/nonos_nox_config/src/deploy/mainnet.rs`; the older Shield pool on Sepolia, in development images alone |

Because the suite is being redeployed, the [listing kinds](nox-marketplace-what-is-sold.md) can shape what Settlement, Escrow and
ProofAnchor accept, before any of it is fixed on chain.

## Parts

- [What is sold: proof work, attested sessions and sealed runs](nox-marketplace-what-is-sold.md)
- [Seller identity, what NOX does, the order of work, risks, and contracts](nox-marketplace-plan.md)

## Decisions

Date: 2026-11-23.

1. **First listing kind: proof work.** Sealed runs do not go live until two gaps are closed: the
   binding of job input and output in the receipt, and the stranger-receipt forgery gap.
2. **Seller enrollment** gets its own design pass, which must not block proof work:
   [nox-marketplace-seller-enrollment.md](nox-marketplace-seller-enrollment.md). It records its own
   decisions.
3. **Contracts carry the extension points from the first deployment,** as described in [Contracts](nox-marketplace-plan.md#contracts-extensible-from-the-first-deployment).
4. **Legal review happens before any mainnet settlement in NOX or ETH goes live.** It does not gate
   design or internal engineering.
