# NOX market: identity, NOX, order of work, risks and contracts

Who a seller is, what NOX does in the market, why the kernel work comes first, the order of work, the risks and open questions, and contracts that can grow; part of [Proposal: a NOX market for confined work](nox-marketplace.md).

## Seller identity

Sellers should be unlinkable across jobs. A TPM quote under one attestation key
links every job a machine does. The anonymous device proof (`userland/capsule_prove`) shows "enrolled
bootloader, enrolled kernel, enrolled device" against a registry whose root the verifier supplies,
without naming the device. The market would publish its own registry root of enrolled seller devices,
anchored in ProofAnchor. A seller proves membership once per job. Enrollment requires a manufacturer EK
certificate, so a software TPM cannot enroll. Who runs enrollment, and how its honesty is checked, is
worked through in [nox-marketplace-seller-enrollment.md](nox-marketplace-seller-enrollment.md).

## What NOX does here

- **The settlement asset** for channels and escrow. The contracts of the suite must be fee exempt, because
  NOX takes up to 300 bps on transfer between non-exempt parties (`userland/nonos_nox_config/README.md`).
  The settle capsule already refuses a contract that is not (`userland/capsule_nox_settle/README.md`).
- **The bond asset.** Sellers of sessions and sealed runs post a ListingBond. A receipt that fails
  verification, or a session record showing service the buyer paid for and did not get, is grounds to
  slash it.
- **Shielded payment** through Shield, once Shield is on mainnet.

This proposal adds no emissions, no staking yield and no governance role for the token.

## Why the kernel work comes first

Every guarantee of [what is sold](nox-marketplace-what-is-sold.md) rests on the kernel. NKA-2026-020 shows an enrolled capsule writing across a physical
frame boundary from the in-kernel ELF relocator. The reported effect is that the write reaches a forged
page-table entry. A capsule with that primitive can rewrite the seal record, the registry and the
histogram, and every receipt it touches would still verify. A market that sells receipts sells the
TCB of the kernel. The TCB reduction under way in this initiative is the precondition for this market. It
cannot ship in parallel.

## Order of work

1. **Precondition.** NKA-2026-020 and the rest of the kernel findings of the audit fixed. ELF parsing and
   relocation out of ring 0. The contract suite redeployed with the listing kinds below in mind.
2. **Proof work.** It is the smallest trust surface, because proofs check themselves. It needs escrow, a
   proof listing type and the verification-dispute path.
3. **Attested sessions.** These reuse nsh, its attestation and its records, and the meter. They need a
   payee side for vouchers and a host listing type.
4. **Sealed runs.** These need receipt v1 (the job slot), EK-chained or anonymous device evidence, and
   a seller-side job runner. The runner takes a job, runs it in its box through `capsule_linux`, asks
   `nonos.prove` for the receipt, and delivers through escrow.
5. **Later.** Bonded boxes for software listings: a publisher stakes behind "this program needs nothing
   outside its declared box". This waits on an open problem. A refused call can come from what a user
   asked the program to do as easily as from the program itself, so refusals alone are weak evidence of
   bad faith.

## Risks and open questions

- **Demand.** No evidence yet that people will pay for any of these. The cheapest test is proof work for
  the publishers of the project itself, before any public listing.
- **Law.** Selling compute and software for a token raises questions about the
  obligations of the marketplace operator in each jurisdiction. This needs legal review before anything is listed.
- **Token control.** The mainnet NOX contract lets its multisig owner change the transfer fee and blacklist
  addresses (`userland/nonos_nox_config/README.md`). Every buyer and seller is exposed to that, and the
  documentation of the market must say so.
- **Dispute judging.** Escrow can judge a chunk that fails its hash. It cannot judge "the proof does not
  verify" or "the receipt is invalid" on chain at an acceptable gas cost. Who arbitrates those, and how
  they are bonded, is open.
- **RPC linkability.** The reads of settle share the circuits of net.anon, so an RPC operator can link what one
  device reads (`userland/capsule_nox_settle/README.md`). The market inherits this.
- **Pricing unit.** NOX only, or NOX with a stable unit beside it. The fee on transfer and price
  volatility both bear on whether sellers will quote in NOX.

## Contracts: extensible from the first deployment

The redeployed suite carries the extension points for every listing kind
now, even where a kind is switched on later. Redeploying a second time costs more than these extension points do.

- **Listings name a kind and a unit.** The catalogue commerce block already carries payee, bond id,
  unit, unit price, price kind, settle mode and proof kind (`userland/marketplace_abi/README.md`, schema
  3). Units are 32-byte tags (`userland/nonos_nox_config/src/units.rs`), so a new kind adds a tag
  without changing the format. ListingRegistry should store the kind and unit tags as given, and refuse
  only those not yet activated.
- **Activation is per kind.** Each kind starts inactive. Activating one binds it, once and permanently,
  to the dispute judge it uses. Proof work activates first; sessions and sealed runs stay inactive until
  their gaps, listed in [What is sold](nox-marketplace-what-is-sold.md), are closed.
- **Escrow takes a dispute judge per kind.** The chunk-hash dispute of today is one judge. A proof-verification
  judge and a receipt judge plug into the same interface later, without moving the escrow.
- **ProofAnchor anchors several kinds of root.** Proofs, receipts and seller-registry roots
  ([seller enrollment](nox-marketplace-seller-enrollment.md)) each get a kind tag.
- **No upgradeable proxies.** A new judge is a new contract bound at activation. Nobody can swap the
  logic behind an escrow that already holds funds.
