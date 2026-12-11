# Formal verification

The goal is a kernel proved more deeply than seL4: every property seL4
proves, and proofs where seL4 has none. The full comparison, with sources,
is [`formal/DEPTH.md`](../../formal/DEPTH.md); the milestones in detail are in
[formal-depth.md](formal-depth.md). The current numbers are in
[`formal/SCOREBOARD.md`](../../formal/SCOREBOARD.md), generated from the
built image.

## seL4, the reference

seL4 has functional correctness from abstract specification to C on ARM,
AArch64, RISC-V and x86-64, and integrity and confidentiality on some of
them: about 10,000 to 12,600 lines of C, about 1.1 million lines of proof
and about 20 person-years. Its proofs do not cover:

- multicore: every verified configuration runs on one core;
- DMA and the IOMMU: assumed absent;
- boot: assumed;
- binary validation: ARMv7 only, not maintained;
- timing: time protection not proved at C level; WCET from a 2011 analysis;
- anything above the kernel: the loader, the signature checks on the trust
  path, program admission.

## Where NØNOS stands

NØNOS is behind seL4 on every row; there is no whole-kernel refinement.

- The capability core is extracted whole with Aeneas, with no axiom. From
  a `Good` state every call of its `step` refines the abstract
  specification (`Formal.Cap.Step`); IPC, notifications, object creation
  and thread join and leave refine theirs; badge authority is proved.
- Opaque declarations that Aeneas leaves as Lean axioms are counted on the
  scoreboard, as are the extracted modules that still contain `sorry`
  bodies. Both counts must reach zero, and the extraction tool must refuse
  a module that contains `sorry`.
- Unsafe and assembly sites without a proof are counted as assumed.
- Proved functions with no code in the image are removed, not counted: a
  proof of code the compiler deletes proves nothing.

## The program

| M | Scope | Beyond seL4 | 0.9.4 target |
|---|---|---|---|
| M1 | abstract specification of the trusted core: capabilities, IPC, memory objects, scheduling | no | complete |
| M2 | whole-core refinement, extracted Rust to specification | no | the whole capability core as one pure `step`, called by the running kernel |
| M3 | integrity, authority confinement, noninterference between capsules | no | integrity and confinement on the capability core |
| M4 | multicore | yes | the capability core lock and orderings proved on n cores |
| M5 | the boot chain and attestation: loader, stage 1, STARK verification, admission | yes | the image checks shared by stage 1 and the loader |
| M6 | DMA confinement through the IOMMU, device revoke, user memory in system calls | yes | DMA confinement and a single path into user memory |
| M7 | the cryptography on the trust path: Ed25519 verification as RFC 8032, ML-DSA-65, constant time | yes | Ed25519 verification correct |
| M8 | binary-level assurance: translation validation, or the compiler assumption stated | yes, if maintained | the assumption named per theorem |
| M9 | timing channels and WCET | yes, if done | status published |

The boundary of each new mechanism is proved as well: thought fork isolation,
the memory recall filter, the agent box rules, the receipt chain and Mesh
pairing.

## Rules for every theorem

- No `sorry`, no `admit`; the three standard axioms of only Lean, printed per
  headline theorem.
- Checked in CI with no step allowed to fail silently.
- Bound to code that runs: a binding to code the compiler removes fails CI.
- Every platform fact is a named hypothesis, never an axiom.

## Claims

`formal/DEPTH.md` puts the whole program at 25 to 40 person-years.
"Deeper than seL4" is claimed only per property, with the theorem beside
it, and the scoreboard is regenerated at every release commit.
