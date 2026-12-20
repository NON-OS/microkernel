# Formal verification: the milestones

The milestones, with their acceptance criteria and sizes. Where the
proofs stand is [formal/DEPTH.md](../../formal/DEPTH.md); the extracted
targets are [formal/proof-targets.md](../../formal/proof-targets.md).

## Parts

- [M1 to M4: the spec, refinement, separation and SMP](formal-depth-kernel.md)
- [M5 and M6: the boot chain, devices, DMA and user memory](formal-depth-devices.md)
- [M7 to M9: cryptography, binaries and timing](formal-depth-trust-path.md)

## Acceptance criteria for every milestone

- Zero `sorry`.
- Axiom closure within `propext`, `Classical.choice` and `Quot.sound`, printed per headline theorem.
- Checked in CI, with no `continue-on-error`.
- Bound to code that runs. The refinement table row of each theorem names the live caller that makes it matter, and a binding into code the compiler can delete fails CI.
- Every platform fact it rests on is a named hypothesis in the theorem statement, never an axiom.

Sizes are in expert person-years and assume one to three proof engineers who know Lean and Aeneas. The sizes are calibrated against published kernel verification figures, scaled to a 10,000-line core in a memory-safe source language.

The program is about 25 to 40 person-years. Calendar time is five to eight years with a team of four or five. The research milestones (M4 to M9) could slip.

## Order

```
M1a ─► M1b-d ─► M2 ─► M3
              │       └─► M4 (needs M2 single-lock shell)
              ├─► M5 ─► M7
              └─► M6
M8B now; M8A after M2; M9 after M2
```

M1 is spec-first, as an executable prototype. The phase-3 Rust is written against `Formal.Cap.Step`, so the refinement is designed in, not retrofitted.
