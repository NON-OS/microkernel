# Lean proof architecture: guarantees and axioms

Part of [the Lean proof architecture](ARCHITECTURE.md): the families of
theorems the tree proves, and the discipline that limits the axioms each proof
rests on.

## Guarantee families

The theorems group into families. Each family is a property the kernel must
hold, stated once as a named theorem and proved over the operation that
implements it.

```
   authority        no attenuation chain ever widens a capability, at the u64
                    Authorization, Capability, CapabilityBits, CapTable, Dispatch

   attestation      no unattested capsule ever runs, whatever the spawn order
                    Spawn, Assurance

   freshness        a booted version rejects every older one; nonces never
                    repeat; the RNG state never regresses
                    AntiRollback, Nonce, Rng, Assurance

   conservation     no page or resource is created or destroyed by any trace
                    MemGrant, Quota, Ring, Stark.Pool, Stark.FeeRouter

   isolation        disjoint regions share no address; DMA and MMIO stay inside
                    their grant; no W and X page survives any map trace
                    Interval, Iommu, Mmio, PageTable, Isolation, Paging

   spatial safety   no out of bounds access; no use after free or double free;
                    a freed page carries no residual secret
                    Bounds, Heap, Zeroize

   liveness order   round robin drops no task; time is monotone; priority is a
                    strict total order; a bounded ring never overruns
                    Scheduler, Timer, Priority, Ring, Tlb

   post quantum     capsule admission binds a classical and a post quantum
                    signature; a total break of Ed25519 alone cannot authorize
                    Assurance
```

The flagship of the set is `Assurance.only_ok_capsules_run`: over the exact
gated admission function, whatever order an attacker requests spawns in, every
capsule that runs is attested, rollback fresh, and post quantum authorized.

## Axiom discipline

Lean prints the axiom closure of a theorem with `#print axioms`. `AxiomProfile.lean`
runs it on every flagship theorem in the tree. The output names, for each one,
the axioms the proof depends on. The whole file is expected to name at most:

```
   propext              propositional extensionality
   Classical.choice     the axiom of choice
   Quot.sound           soundness of quotients
```

These are the three standard axioms of Lean. Many theorems here depend on fewer, and
some on none. What never appears is `sorryAx`, the marker Lean inserts wherever
a `sorry` stands in for a missing proof. The continuous integration job greps
the profile output for `sorryAx` and fails the build if it finds one, so an
incomplete proof cannot land.

No cryptographic assumption is taken as an axiom in this tree. The STARK and FRI
soundness properties that a proof carrying design would ordinarily assume are
themselves proved here, from the standard axioms, in `Nonos/Stark/`.
