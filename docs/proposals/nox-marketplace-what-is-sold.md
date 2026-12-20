# NOX market: what is sold

The three kinds of confined work the market lists: proof work, attested sessions and sealed runs; part of [Proposal: a NOX market for confined work](nox-marketplace.md).

## What is sold

Three listing kinds, ordered by how little the buyer has to trust the seller.

### 1. Proof work

**The good.** A STARK proof for a statement the buyer names, priced in the existing `proof` unit.

**Who buys.** Publishers who need attestation trailers for their capsules, and anyone who needs a
NØNOS-format proof produced by a machine with more memory than theirs. The device prover alone needs
3 GiB free and peaks near 2.6 GB (`userland/capsule_prove/README.md`).

**Why the seller needs no trust.** A STARK proof checks itself. The buyer verifies it with the same
verifier the kernel or the evaluator uses, and pays only for a proof that verifies. Escrow fair delivery
already supports this: the proof arrives encrypted under a committed key, the key is revealed on chain,
and a chunk that fails its hash is disputable (`userland/nonos_nox_chunks`). A proof that decrypts
correctly yet fails verification needs one addition: a dispute path whose evidence is the failing
verification, judged off chain under a bonded arbiter, or on chain once a verifier contract is affordable.

**The limit.** This is only for statements whose witness the buyer can hand over. A capsule bytes are
public, so trailers qualify. A shielded spend does not: handing its witness to a stranger gives
away the privacy of the payment, so Shield spends stay on the machine of the buyer.

### 2. Attested sessions

**The good.** Time on the NØNOS machine of someone else, over nsh/1, priced per `second`.

**Why NØNOS.** The nsh client checks the host before it sends any credential: a NONOSATT v5 document,
a TPM quote, the PCRs of the release, the event rules of PCR 4, and an IOMMU that was enforcing
(`docs/nsh/nsh-v1-attest.md`, `userland/nsh_attest`). The session runs under a role grant that names
what it may do (`docs/nsh/nsh-v1-roles.md`). The host signs a chained session record that can be
checked offline (`docs/nsh/nsh-v1-record.md`). A live session keeps nothing after power-off. A rented
Linux VPS offers none of this.

**Payment.** The meter of the buyer opens a prefunded channel to the payee of the host and signs a cumulative
voucher each minute. The host keeps serving while vouchers keep arriving and stops when they stop. The
signed session record is the evidence if the two disagree about time served.

**What is missing.**
- A payee side for vouchers. Today the meter is the payer and settles its own vouchers through
  `nox_settle` DRAIN path (`userland/capsule_payment/README.md`). A host needs to receive, check and
  later redeem them.
- A listing type in `ListingRegistry` and `marketplace_abi` for a host.
- A way for a buyer to choose among hosts without learning who they are (see [Seller identity](nox-marketplace-plan.md#seller-identity)).

### 3. Sealed runs

**The good.** "Run this program, in this box, on my input, and give me the output with a receipt."

**Who buys.**
- Someone who wants to run a program they did not write, such as a model-written agent, on a machine
  that is not theirs, under a box they chose. This is `linux --box` (`README.md`, *Run a program you did
  not write*) sold as a service.
- Someone without the memory for a local model tier.
- Someone who needs a job done over Nym or Tor from a machine whose route is already up.

**The evidence.** An AgentProof receipt (NAPR v0) binds a release kernel, measured into PCR 9, to a
sealed run of a named program in a named box. Its verifier checks:
- the TPM quote and the release PCRs;
- the IOMMU state;
- every capsule that was running, and which of them held Network;
- that the run finished with no saturated counts (`docs/agentproof/receipt-verify.md`).

An isolation STARK can be added to show that no call outside the declared set succeeded, without
revealing counts (`userland/isolation_stark`).

**What is missing, and is required before this can be sold.**
- **The receipt does not bind the input of the job or output.** The NFSR record holds the supervisor, the
  app_id, a trace digest and a histogram commitment (`src/process/foreign/seal/record.rs`). `MkSealNote`
  admits only the APP_ID and DIAG slots (`src/process/foreign/seal/sys_note.rs:34`). A seller could run
  the right program on the wrong input and still produce a valid receipt. A receipt v1 needs a job slot
  carrying BLAKE3 of the input and of the output, written by the vendor supervisor. The receipt then
  trusts `capsule_linux` to report those digests faithfully. That is one more reason the Linux
  personality should be small, and the startup work in this initiative points the same way.
- **Receipts from strangers must chain to real hardware.** v0 pins the attestation key on first use and
  checks no EK certificate chain (`docs/agentproof/receipt-verify.md`, *The trust file*). Between
  strangers, first-use pinning proves nothing: a seller running a modified kernel against a software TPM
  would produce receipts that verify under their own pinned key. Sealed runs and attested sessions need
  either EK certificate validation or the anonymous device proof against a registry of enrolled devices.
- **Confidentiality against the operator is not offered.** The box confines the program. It does not
  confine the person who owns the hardware, who can read memory with physical access (adversary A3 in
  the threat model of the audit). The listing must say so, and buyers with secret inputs should not use it.
