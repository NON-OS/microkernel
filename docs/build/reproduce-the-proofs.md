# Reproduce the proofs

Every proof NØNOS claims can be run again on your own machine, from the tree, with pinned tools. This page lists the tools, the exact versions, the commands, and what each result means. The commands are the ones the `verify` and `lean` workflows run (`.github/workflows/verify.yml`, `.github/workflows/lean.yml`); if a command here and a workflow disagree, the workflow is right.

## What there is to check

| Layer | Where | Tool and pin | What a pass means |
|---|---|---|---|
| Lean specification | `verification/lean` | Lean 4.15.0 ([lean-toolchain](../../verification/lean/lean-toolchain#L1 "v4.15.0")), no mathlib | The theorems about capabilities, isolation, the spawn path, page-table permissions, attestation and the power-off wipe check, and none uses `sorry` or an axiom beyond the standard three. |
| Rust to Lean extraction | `verification/extraction` | Charon `nightly-2026.07.02` ([`.github/workflows/verify.yml:283`](../../.github/workflows/verify.yml#L283 "nightly-2026.07.02")), Aeneas `nightly-2026.07.06-45061fa` ([`.github/workflows/verify.yml:286`](../../.github/workflows/verify.yml#L286 "nightly-2026.07.06-45061fa")), Rust `nightly-2026-06-01` ([`.github/workflows/verify.yml:275`](../../.github/workflows/verify.yml#L275 "nightly-2026-06-01")), Lean `v4.30.0-rc2` ([lean-toolchain](../../verification/extraction/lean/lean-toolchain#L1 "v4.30.0-rc2")) with mathlib | The Lean in the tree is exactly what the extraction tools produce from the source of the kernel itself, and the refinement theorems about it check. |
| Verus | `verification/verus` | Verus `0.2026.06.28.1847ab3` ([`.github/workflows/verify.yml:156`](../../.github/workflows/verify.yml#L156 "VERUS_VERSION")), Rust 1.96.0 ([`.github/workflows/verify.yml:157`](../../.github/workflows/verify.yml#L157 "1.96.0")) | The theorems about capability bits, page-table permission bits and IPC length gates, as restated in that crate, verify. |
| Kani | `userland/*_proofs`, `nonos-attest-path`, `nonos-bootloader/boot_proofs` | Kani 0.67.0 ([`.github/workflows/verify.yml:143`](../../.github/workflows/verify.yml#L143 "kani-version")) | The model-checking harnesses hold. |
| Host proof crates | `userland/*_proofs` | the pinned Rust nightly | Each crate runs the shipped source through `#[path]` and its tests pass. |

`verification/ASSUMPTIONS.md` and `verification/extraction/ASSUMPTIONS.md` say what these checks take on trust, and [Proving the kernel](../overview/proving-the-kernel.md) says what is and is not proved. A pass on this page is a pass on that scope and no wider.

## What you need

- An x86_64 Linux machine. The workflows use `ubuntu-latest`; the extraction tools are fetched as `linux-x86_64` builds. macOS on Apple silicon can run `nix flake check` (CI does) but not the extraction or Verus jobs described below.
- `git`, `curl`, `python3` (3.10 or newer), `rustup`, `gcc`/`clang` and a few GB of free disk. The extraction job has a 150-minute limit in CI ([`.github/workflows/verify.yml:263`](../../.github/workflows/verify.yml#L263 "timeout-minutes")).
- No release keys, and no network after the downloads.

Clone the tree and stay in it:

```sh
git clone https://github.com/NON-OS/microkernel.git
cd microkernel
```

## Everything at once, with Nix

```sh
nix flake check -L --keep-going
```

This builds and runs every proof crate and static check that does not need its own toolchain. It is the first job of the `verify` workflow ([`.github/workflows/verify.yml:49`](../../.github/workflows/verify.yml#L49 "flake-check")). Kani, Verus, the Lean specification and the extraction pin their own toolchains and run separately, below.

## Parts

- [Steps 1 to 3: the Lean specification, Rust to Lean extraction, and the evidence file](reproduce-the-proofs-lean.md)
- [Steps 4 to 6: Verus, Kani, and the host proof crates](reproduce-the-proofs-rust.md)

## When something fails

- **`regen.py` reports a difference.** The kernel source changed after the Lean was generated. Run `python3 tools/extraction/regen.py --repo-root . --write`, then rebuild the Lean (step 3) and fix any refinement theorem whose generated definition changed.
- **`lake build` reports an error in a `*Refinement.lean` file.** The generated definition it proves things about changed shape. The error names the theorem; the fix is in that file, never a weaker statement.
- **`stated_axioms.py` names an axiom.** A proof now relies on something not on the list. Either remove the dependency or state the axiom, with the reason, in `verification/extraction/ASSUMPTIONS.md`.
- **A floor drops.** `proven_functions.py` only allows the count to fall when code a proof covered was deleted; `tools/ratchets/proven_floors.py` records each such case.

Open an issue at <https://github.com/NON-OS/microkernel/issues> with the command and the last lines of its output if a step here does not reproduce on a clean machine. That is a bug in this page or in the tree.

## See also

- [Proving the kernel](../overview/proving-the-kernel.md)
- [Tests and proofs: Lean](../contributing/tests-and-proofs-lean.md)
- [Reproducible builds](reproducible-builds.md)
- [The seal](seal.md)
