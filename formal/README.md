# NØNOS whole-system kernel model

eKisNonos

`formal/` is one Lean 4 state machine for the security-critical core of the
kernel, and five properties proven over every state it can reach. The
per-mechanism proofs in `verification/lean` each look at one function; this
model puts the capsules, their capability words and tokens, their page
mappings, frame ownership, the surface registry and IPC into one state and
one step relation, so the theorems hold across every interleaving of spawn,
grant, revoke, map, unmap, IPC, surface sharing and teardown.

The model is fed from the code. The capability bits, the ABI syscall list,
the syscall-to-capability table and the manifest signature policy are
generated from the Rust by `scripts/gen_tables.py`; CI regenerates them and
fails on any difference, and `userland/kernel_proofs` evaluates the generated
table against the real `cap_table::is_allowed` on every registered syscall.

## Build

```sh
cd formal
lake build                 # every theorem checks, zero errors
scripts/check_axioms.sh    # axiom closure of the headline theorems
python3 -I scripts/gen_tables.py --check   # tables match the Rust
```

Toolchain `leanprover/lean4:v4.15.0` (`lean-toolchain`), core Lean only, no
mathlib. `verification/lean` is a path dependency so the model cites its
lemmas instead of proving them again. A clean build takes a few seconds. The
`formal` job in `.github/workflows/lean.yml` runs all three commands and
publishes the axiom profile.

`scripts/export_graph.py --tree formal --out graph-formal.json` writes the
theorem and dependency graph: every declaration with its kind, statement,
file and line, the declarations it uses, its axiom closure and its status
(proved, trusted hole or sorry), read from the built tree by Lean itself.
`--tree extraction` writes `graph-extraction.json` for the extracted code.

## Parts

- [What is proven](docs/proven.md)
- [What is assumed, how the model maps to the code, and the gaps](docs/assumed.md)

## Layout

```
formal/
  lakefile.toml, lean-toolchain, lake-manifest.json
  Formal.lean              root import
  Axioms.lean              #print axioms for every headline theorem
  Formal/Bits.lean         capability words
  Formal/Req.lean          the cap table expression language
  Formal/Data/*.lean       generated from the Rust; do not edit
  Formal/State.lean        kernel state
  Formal/Admission.lean    the admission decision and the Platform
  Formal/Gate.lean         the syscall gate
  Formal/Step.lean         handlers, steps, Reachable
  Formal/Proofs/*.lean     invariants and their preservation
  Formal/Headline.lean     the five properties
  scripts/gen_tables.py    table generator and drift check
  scripts/check_axioms.sh  axiom and escape-hatch gate
```
