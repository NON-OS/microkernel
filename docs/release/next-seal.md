# What the next seal carries

Changes on `main` since 0.9.3.5 that the next trust seal has to take in.

## Capsules whose grant changed

A release image ships the committed manifest, and the kernel build refuses one
that grants other caps than its `Capsule.mk` ([`scripts/check_sealed_caps.py`](../../scripts/check_sealed_caps.py)),
so the next seal signs these again (release row REL-9). `tools/nonos-preflight`
says each on every run (`PENDING`, which pins the exact sealed and wanted caps
it excuses) and fails on any other drift.

| Capsule | Sealed | Capsule.mk | Why |
|---|---|---|---|
| browser | `0x183d` / `0x100` | `0x187d` / `0x100` | FileSystem, for downloads |
| linux | `0x104001979` / `0x600000004` | `0x104001979` / `0x610000004` | Keyring, for the key of a kept home, asked for by the run role |
| nsh-attest | `0x80000079` / `0x100` | `0x8000080000079` / `0x100` | Enrol, for the EK, its certificate, the AK and credential activation |

## Capsules with no trust set

Two registry tools ship in the release images with no certificate,
manifest or trailer under `nonos-data/trust/capsules`: `cpython` and
`libc-test`. `scripts/baselines/unsealed.txt` lists them, and the next seal
writes their trust sets.

## The proof corpus root changes

The corpus root is the hash [`verification/lean/proof-corpus-root.sh`](../../verification/lean/proof-corpus-root.sh) prints, the one the kernel attestation binds to. It changes twice in this work, so the next seal enrols the new root, and an attestation checked against the old one fails.

| | root | Nonos modules | theorems | extraction and formal files |
|---|---|---|---|---|
| 551bbd34 | `a50623697d5603affddcc640b5090f588859f9adc7058ffd9c8a5f1981adbff9` | 201 | 1604 | not hashed |
| this tree | `91c525795da01179026aef322c107777d0f02b0d3712c923a05010449fa75b92` | 197 | 1584 | 6914 |

**What the root covers now.** Before, it hashed the toolchain, every `.lean` file under `verification/lean/Nonos` and the axiom digest. A change under `verification/extraction` or `formal/` left it unchanged, although the level-1 bindings rest on the extraction tier (`verification/lean/REFINEMENT.md`): its crates mount the kernel source, its Lean is what Charon and Aeneas produce from them, and its refinement theorems import `formal/`. The script now also hashes every file under those two trees, by path and sha256, with build output left out (`.lake`, cargo `target`, Charon `.llbc`, Python caches). It hashes them without building them; the verify workflow checks them.

**What changed under the corpus.** The dead ELF trees were deleted, among them `src/elf/reloc`, which `Nonos.ElfReloc` and `Nonos.Bounds` described.

- `Nonos/ElfReloc.lean` now models the relocation gate the loader runs ([`src/elf/loader/core/relocate.rs`](../../src/elf/loader/core/relocate.rs)): RELATIVE only, eight aligned bytes inside a writable segment. It also models the page split of [`src/memory/asid_store/pieces.rs`](../../src/memory/asid_store/pieces.rs), with nine theorems in place of three.
- `Nonos/Bounds.lean` keeps its theorems, and its header now names `covers` in [`src/elf/loader/core/writable.rs:42`](../../src/elf/loader/core/writable.rs#L42 "covers").
- `AxiomProfile.lean` names the new ElfReloc theorems.
- The extraction retired seven crates bound to deleted code, and the elf crate now extracts `covers`.
- The new system call `MkTpmOwner` adds a row to [`formal/Formal/Data/Syscalls.lean`](../../formal/Formal/Data/Syscalls.lean), which [`formal/scripts/gen_tables.py`](../../formal/scripts/gen_tables.py) writes. The cap_table extraction and its refinement rows were regenerated with it (`python3 tools/extraction/regen.py --only cap_table`, [`tools/extraction/cap_table_rows.py`](../../tools/extraction/cap_table_rows.py)).
- The whole-file module extraction came in with the proofs work: 466 kernel files, each a crate under `verification/extraction/module` and a Lean module under `NonosExtraction/Mod*`, with the never-fails theorems proved on them, and the formal models of the capability, IPC and memory objects, the workbench, job control, faults, raw networking and DMA consent. The file count under the two trees goes from 2595 on main to 6914, after the extraction crates the kernel work retired.
- The kernel work deleted the code four Nonos models described (the delegation chain, the fd allocator, the reader-writer lock and the semaphore), and their modules went with it: 201 modules to 197.
- The capability table was regenerated again for the bits and system calls the kernel gained since (ProcessSpawn, Workbench, RawNetInject, RawNetCapture; MkProcSpawn, MkJob, MkTpmOwner, MkWorkbenchOf, MkWorkbenchConsent), and its refinement rows with it.

Without the widening, the rebinding alone gave `14958123285758bae52129574a82cfb3c470c7e268c698fd427578d9b3324852`. The other findings fixed on this tree leave the core part of the root unchanged.

Recompute before sealing: `bash verification/lean/proof-corpus-root.sh`. Any later change under `verification/lean/Nonos`, `verification/extraction` or `formal/` moves the root again, and the seal takes the value printed then.
