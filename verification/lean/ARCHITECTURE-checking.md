# Lean proof architecture: checking and scope

Part of [the Lean proof architecture](ARCHITECTURE.md): how the tree is
checked, how to reproduce the build, and the scope of the layer, stated
plainly.

## How it is checked

```
   .github/workflows/lean.yml
        |
        |  1. elan reads lean-toolchain, pins the Lean version
        |  2. lake build              0 errors iff every theorem checks
        |  3. lake env lean AxiomProfile.lean > axioms.txt
        |        grep sorryAx -> fail
        |  4. inventory + manifest    theorem counts, per module listing
        |  5. upload-artifact         lean-evidence/  (axioms, inventory, manifest)
        v
   a green run is a record: this commit, this toolchain, these theorems,
   on these axioms, with no sorry
```

The evidence is not a claim in a README. It is the output of the kernel of Lean,
captured per commit and kept as a build artifact.

## Reproducing it

```
   cd verification/lean
   lake build                       # every theorem, 0 errors
   lake env lean AxiomProfile.lean  # the axiom closure of each flagship theorem
```

The toolchain is pinned in `lean-toolchain`. The development uses only Lean
core library, no mathlib, so any machine with the pinned Lean reproduces the
result without fetching a proof library.

## Scope, stated plainly

This is a suite of machine checked security properties over the trusted path of
a real bare metal kernel. It is not a full functional correctness proof of the
entire kernel, and it does not claim to be. A 243k line
kernel with real drivers, paging and interrupts is far larger than the ~10k
lines of the smallest verified kernels, and full functional correctness at that scale is a
multi year program on its own.

What this layer does provide is a growing body of properties, each proved by
machine on a minimal axiom base, over models tied to the code the kernel runs,
with the cryptographic soundness that a proof carrying system usually assumes
proved rather than assumed. The theorem count and the per module inventory are
published by the CI job on every commit.
