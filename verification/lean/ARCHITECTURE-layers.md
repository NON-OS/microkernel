# Lean proof architecture: the stack and the layers

Part of [the Lean proof architecture](ARCHITECTURE.md): how the tree sits
between the kernel source and the theorems, and its layers in the l4v sense.

## The stack

```
        NONOS kernel            Rust, x86_64, bare metal, ~243k LOC
             |
             |   Aeneas          Rust -> Lean, for the capability core
             v
   +-------------------------+
   |  Lean specification     |   verification/lean/Nonos/*.lean
   |  state machines +       |   pure Nat / Prop, no mathlib
   |  predicates + operations|
   +-------------------------+
             |
             |   lake build      every theorem checked by Lean kernel
             v
   +-------------------------+
   |  theorems               |   400+, zero sorry
   +-------------------------+
             |
             |   #print axioms   AxiomProfile.lean
             v
     propext    Classical.choice    Quot.sound
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
     the only foundation any proof is allowed to use
```

The chain runs top to bottom. The kernel is Rust on real silicon. Aeneas
translates the capability code from Rust into Lean so the proofs can talk about
the real implementation, not a paraphrase of it. The specification layer models
each subsystem as a small state machine over `Nat` and `Prop`. The theorems are
the security properties, proved against those models. `#print axioms` reports
the exact set of axioms each proof depends on, and that set is never anything
but the three of Lean.

## Layers, in the l4v sense

```
   abstract spec        Nonos/Capability.lean, Authorization.lean, ...
        |                a capability is a membership function over ids;
        |                attenuate is meet; grant is join; ...
        v
   word-level model     Nonos/CapabilityBits.lean
        |                the same lattice, denoted onto the u64 the kernel
        |                executes: & is attenuate, | is grant, & !bit is revoke
        v
   extraction           verification/extraction/lean  (Aeneas)
        |                Caps.lean is generated from the Rust; Refinement.lean
        |                and PolicyRefinement.lean tie it to the abstract spec
        v
   implementation       src/ (Rust) and the *_proofs differential harnesses
```

The point of the middle layer is that the capability theorems are not proved
about a convenient abstraction and then hand waved onto the code. `attenuate`,
`grant` and `revoke` are proved to denote exactly the bitwise `&`, `|` and
`& !bit` on a 64 bit word, which is what the kernel runs. `word_chain_never_widens`
is the abstract non amplification theorem landed on that word.
