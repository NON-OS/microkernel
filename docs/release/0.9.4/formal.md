# 0.9.4 rows: formal verification

Every boundary rule proved in Lean 4 over the code that runs, and deeper than
seL4 where seL4 has no proof. "Deeper than seL4" is stated per property,
with the theorem beside it. Roadmap: [formal.md](../../roadmap/formal.md),
[proofs.md](../../roadmap/proofs.md); counts in `formal/SCOREBOARD.md`.

| Row | Gate | Area | Status |
|---|---|---|---|
| F-1 | proof holes at 0 (21 today, each trusted and stated: inline assembly, model-specific registers, raw pointers, linker symbols; `verification/extraction/holes.md`, held by `tools/ratchets/proof_holes.py`) | kernel | open |
| F-2 | 0 sorry, 0 admit, no axiom beyond Lean three in a claimed theorem (S4) | kernel | open |
| F-3 | the extraction refuses a module with a hole (`tools/extraction/regen.py` stops on `holes.refusal` before it writes or compares a file; the ratchet holds the 21 listed) | kernel | built |
| F-4 | the scoreboard in every report: holes, functions tied to the model, functions refined | kernel | built |
| F-5 | M1: the full abstract specification | kernel | open |
| F-6 | M2: the whole capability core refined to the specification, Revoke and IPC included | kernel | open |
| F-7 | M3: integrity and confinement over the refined core | kernel | open |
| F-8 | M4: multicore | kernel | open |
| F-9 | M5: the boot chain and admission. A bounded slice in two parts. The signed chain as the nonos-sign verifier checks it, the one verify.nonos.software and the offline tools use (`formal/Formal/Boot/Admit.lean`, `AdmitChecks.lean`, `AdmitRun.lean`): over every reachable state, re-checked against the policy and time in force, each admitted capsule has a manifest naming its certificate, verifies under both Ed25519 and ML-DSA-65 (trust anchor over the certificate, an unrevoked certificate key over the manifest), has a certificate not revoked and inside its window, and asks only caps under its ceiling; with either scheme unforgeable the key holders signed (EUF-CMA, idealized: the theorems hold except with the forgery advantage of the scheme; one scheme holding is enough, the hybrid). Capsule spawn in the kernel (`Spawn.lean`, the preflight of `capsule_spawn/runner`): each running capsule passed that chain, runs the image its signed payload hash names, was installed caps inside its declared caps, its certificate ceiling and the image ceiling, and its v5 trailer opens its own context at its slot under the kernel root, so two capsules at one slot run images that measure the same. The kernel verifier and nonos-sign are separate code held to one model, not to each other. Not proved of the Rust code; the decoders, the measurement and the schemes themselves (F-11) are out of scope | kernel | partial |
| F-10 | M6: DMA through the IOMMU and user memory. A bounded slice: the DMA grants of the broker as a model (`formal/Formal/Cap/DmaGrant.lean`, `DmaGrantRun.lean`); over every reachable state no frame a device reaches is free, a device reaches only frames of its own grant or quarantined ones, each under the claim it holds now, a device with no claim reaches nothing, and quarantine is never lifted. Not proved of the Rust code; the surface imports of user memory and the remapping hardware are out of scope | kernel | partial |
| F-11 | M7: Ed25519 and ML-DSA-65 verification. A bounded slice, the guards of the kernel Ed25519 verifier (`formal/Formal/Crypto/Ed25519Verify.lean`, from `signature.rs` `verify` and `scalar/ops.rs` `sc_ge`): the borrow loop of `sc_ge` is the integer comparison on 32 little-endian bytes, so an accepted signature has S < L; A and R are of large order; the equation [S]B = R + [k]A holds on encodings, no cofactor; with the base point of order L and the encoding one to one, one R, key and message allow at most one accepted S. And the guards of the ML-DSA-65 verify the kernel runs (`MlDsaHint.lean`, `MlDsaVerify.lean`, from PQClean ml-dsa-65/clean `crypto_sign_verify_ctx`, `unpack_sig`, `poly_chknorm`, `polyz_unpack`): an accepted signature is 3309 bytes, its hint decodes into strictly increasing rows of at most OMEGA indices, each z value lies strictly inside the GAMMA1 - BETA bound, c equals the hash, and two accepted signatures with the same c, z and hint are the same bytes. The curve, the Ed25519 decoder, the NTT, rounding and hint use, the hashes and EUF-CMA of either scheme are out of scope; the Ed25519 decoder does not refuse non-canonical encodings (NKA-2026-169) | kernel | partial |
| F-12 | M8: the compiler assumption stated per theorem | kernel | open |
| F-13 | M9: timing | kernel | open |
| F-14 | the fork isolation of the thought (TH-6) | kernel | open |
| F-15 | The Memory recall filter (M-3). A bounded slice of src/thought/grant (`formal/Formal/Thought/Grant.lean`, `Recall.lean`): `recall` keeps a record exactly when its label is covered, which is exactly when `check` allows a recall of that label, in store order and each once, with kept and refused adding up to the records; the merge of `narrow` keeps exactly the labels in both sets and stays sorted, so a request the narrowed grants allow each set allows, and over any chain of forks a record kept is one the root keeps. `covers` is taken as membership (binary search on the sorted labels). Not proved of the Rust; no kernel caller of `recall` on main; the ranking, the store and its encryption are out of scope | kernel | partial |
| F-16 | the agent box rules | kernel | open |
| F-17 | the receipt chain | kernel | open |
| F-18 | Mesh pairing | kernel | open |
| F-19 | the rights of the bot (BOT20) | kernel | open |
| F-20 | the NOX contracts' specification: the fee split, no privileged function, conservation of balances | desktop | open |
| F-21 | the scoreboard beside the proved properties of seL4, per property (existing CMP-FRM) | kernel | open |
| F-22 | every core change lands with its extraction regenerated and the Lean build green | kernel | open |
