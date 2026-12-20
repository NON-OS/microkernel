# Tests and proofs: Lean

Part of [Tests and proofs](tests-and-proofs.md).

## Lean

`verification/lean` is a Lean 4 development with no mathlib. Its
`defaultTargets` names one library, `Nonos`
([`verification/lean/lakefile.toml:2-5`](../../verification/lean/lakefile.toml#L2-L5 "Nonos")), and `verification/lean/lean-toolchain`
pins Lean 4.15.0. The evidence file counts 198 modules and 1586 `theorems`, and
`sorry_count` is 0 (2026-12-19, [`verification/evidence/EVIDENCE.json:7432-7435`](../../verification/evidence/EVIDENCE.json#L7432-L7435 "sorry_count")). The `lean`
workflow runs `lake build`, then fails if the axiom profile shows `sorryAx`
(`.github/workflows/lean.yml:49-60`).

```
cd verification/lean
lake build
```

The whole procedure, with every tool and pin, is on [Reproduce the proofs](../build/reproduce-the-proofs.md).

## Extraction and Verus

Charon and Aeneas lower Rust MIR into Lean. On 2026-12-20, 1040 functions are
extracted; 555 are counted `substantive` and 485 `trivial`
([`verification/evidence/EVIDENCE.json:31-35`](../../verification/evidence/EVIDENCE.json#L31-L35 "trivial")). The classes come from names,
not from what a theorem states (`tools/ratchets/proven_classify.py`): a
function is counted when a theorem in a file importing its module names it,
and `substantive` when its name is in the statement of a theorem rather than only
its proof. Read the counts as "named by a theorem", not "proved correct"
(NKA-2026-034). `tools/ratchets/proven_functions.py` holds the named count to a
floor that may only rise, except when the code a theorem named is deleted.

`verification/verus` proves theorems about capability bit operations, page-table
permission encoding and IPC length guards as restated in its own spec functions.
It mounts no kernel file, so a kernel change does not reach it;
`verification/README.md` says so. It has 6 `source_files`
([`verification/evidence/EVIDENCE.json:7440`](../../verification/evidence/EVIDENCE.json#L7440 "source_files")).

## Fuzzing

`fuzz.yml` runs cargo-fuzz every night on its `cron`, at 01:00 UTC, over the
twelve targets in its `matrix`, from `v4_parse` in `nonos-attest-path` to
`linux_policy` in `userland/market_proto` (`.github/workflows/fuzz.yml:12-68`).
Each target runs for `SECONDS_PER_TARGET`, 1800 seconds unless a manual run asks
for another length (`.github/workflows/fuzz.yml:69-70`). A crash fails the run,
and the log and the crashing input, from the crate `artifacts` directory, are
kept with the run (`.github/workflows/fuzz.yml:96-104`).

```
cd userland/kernel_proofs/fuzz
cargo fuzz run elf_header corpus/elf_header -- -max_total_time=60
```

Not tested in this release.

## See also

- [Code style](code-style.md)
- [Review](review.md)
- [CI](../build/ci.md)
- [The Nix flake](../build/nix-flake.md)
- [Reproducible builds](../build/reproducible-builds.md)
- [Contributing](README.md)
