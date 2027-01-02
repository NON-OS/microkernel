# Formal verification and STARK attestation

Formal verification is the Lean 4 work over NONOS: the hand-written models in `formal/`, the Lean corpus in `verification/lean`, and the extraction tier, which lowers kernel Rust to Lean through Charon and Aeneas and proves theorems of the result. 0.9.4 adds whole-file extraction of kernel modules, a refinement of the capability core to its specification with integrity, confinement and noninterference over it, a per-theorem assumption table, and a scoreboard measured against the built image. On the attestation side it adds format 8 proofs for the kernel and loader slots, a native slot-bound path for capsules, the NPSB1 proof bundle, and the NOX proof profile in `stark-attest`. The release side of the same work (seal, gates, supply chain) is in [security-build-release.md](security-build-release.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    SRC[kernel Rust in src/]:::ring0
    EXT[Charon and Aeneas, modules.json]
    REF[refinement theorems, NonosExtraction]
    SPEC[formal/ model, Formal.Cap]
    TAB[formal/assumptions.json]
    HOLE[18 proof holes]:::refused
    ROOT[proof-corpus-root.sh]:::trusted
    ENR[nonos-stark-enroll]:::trusted
    TRL[roots and trailers]:::trusted
    GATE[kernel and loader gates]:::ring0
    NO[refused, code 7 or 8]:::refused
    BUN[NPSB1 bundle]:::ring3
    VER[nonos-proof-verify]:::ring3
    NOX[stark-attest NOX profile]
    SRC -->|"whole files via #[path]"| EXT
    EXT -->|"generated Lean"| REF
    EXT -->|"bodies Aeneas cannot translate"| HOLE
    REF -->|"each call is one Step"| SPEC
    SPEC -->|"tier, code, axioms per theorem"| TAB
    REF -->|"sources hashed"| ROOT
    SPEC -->|"sources hashed"| ROOT
    ROOT -->|"corpus root"| ENR
    ENR -->|"format 8 proofs, v5 paths"| TRL
    TRL -->|"trailer at spawn and boot"| GATE
    GATE -->|"bad proof or path"| NO
    GATE -->|"device statement"| BUN
    BUN -->|"framed entries"| VER
    NOX -->|"Fp4 FRI, transcript"| VER
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Extraction tier

- **Whole-file module extraction.** `tools/extraction/module_crate.py` mounts a kernel file whole as a crate and `--check` rebuilds each one and fails on drift; `never_fails.py` writes a `<f>_never_fails` theorem for each extracted function, where a panic or an overflow is an error result the theorem must rule out. At 0.9.3.5 the tier was crate-based only: `crates.json` listed 391 crates, there was no `modules.json`, and `NonosExtraction` held 815 Lean files. On main `modules.json` lists 485 kernel files, `crates.json` 341 crates, and `NonosExtraction` 2,679 Lean files. Row F-22 records 340 crates, 1,038 entry points, 476 modules with 0 drifted and a `lake build` of 5,580 jobs with no error at cc97fd1e6. [`verification/extraction/modules.json:7`](../../../verification/extraction/modules.json#L7 "modules"), [`tools/extraction/module_crate.py:56`](../../../tools/extraction/module_crate.py#L56 "shared_names"), [`tools/extraction/never_fails.py:25`](../../../tools/extraction/never_fails.py#L25 "never_fails")
- **Proof holes named and ratcheted.** Each body Aeneas could not translate is listed with its declaration, explained in `holes.md`, and may only leave the list; `regen.py` refuses a module with a hole before it writes or compares a file. 18 are listed (F-1). [`verification/extraction/proof-holes.txt:5`](../../../verification/extraction/proof-holes.txt#L5 "ModArchX8664CpuXstate"), [`tools/ratchets/proof_holes.py:46`](../../../tools/ratchets/proof_holes.py#L46 "found"), [`tools/extraction/holes.py:100`](../../../tools/extraction/holes.py#L100 "refusal")
- **Extraction held on every change.** The `extracted modules current` step regenerates every module and crate a change reaches and fails on drift (F-22). [`nonos-ci/local-checks.sh:128`](../../../nonos-ci/local-checks.sh#L128 "check_changed")

### Capability core: refinement, integrity, noninterference

- **Refinement (F-6).** `run_refines` proves that from a `Good` state every `life::run` call that returns `Ok` is one `Formal.Cap.Step`, and a refused call changes nothing; `runs_reachable` keeps every sequence of run, mask change, join, leave and close calls inside reachable states. `take_fresh` proves the object allocator never hands out an id twice. Rests on: the start state is `Ready`, the caller acts, and the process-table order (`PROCESS_TABLE.add` before join, `finalize` after leave) is a model, not extracted code. [`CapCoreLifeRunRefinement.lean:35`](../../../verification/extraction/lean/NonosExtraction/CapCoreLifeRunRefinement.lean#L35 "run_refines"), [`verification/extraction/lean/NonosExtraction/CapCoreLifeRunsRefinement.lean:36`](../../../verification/extraction/lean/NonosExtraction/CapCoreLifeRunsRefinement.lean#L36 "runs_reachable"), [`verification/extraction/lean/NonosExtraction/ObjectsFreshRefinement.lean:30`](../../../verification/extraction/lean/NonosExtraction/ObjectsFreshRefinement.lean#L30 "take_fresh")
- **Integrity and confinement (F-7).** A call that changes a capability slot was made possible by an acting holder of a capability to it (`run_slot_integrity`, under `Formal.Cap.Inv`); holdings stay inside a transfer-closed policy (`run_confined`, under `IpcInv`). [`verification/extraction/lean/NonosExtraction/CapCoreLifeIntegrityRefinement.lean:28`](../../../verification/extraction/lean/NonosExtraction/CapCoreLifeIntegrityRefinement.lean#L28 "run_slot_integrity")
- **Noninterference over the specification (F-7).** `noninterference` proves that two runs from reachable states a set `D` sees alike, in which outsiders take any steps and members make the same calls, end in states `D` sees alike, from `local_respect` and `step_consistent`. Premises: `Sep`, `MapSep` and `Owned` at both starts, no outsider step takes a free pid of `D`. Outside the statement: the allocation channel, the same send, receive, mask change, close or last leave by a member in both runs, timing (F-13), DMA (F-10) and multicore (F-8). Over the code, `run_local_respect` holds of the extracted `life::run`. [`formal/Formal/Cap/Noninterference.lean:92`](../../../formal/Formal/Cap/Noninterference.lean#L92 "noninterference"), [`formal/Formal/Cap/LocalRespect.lean:44`](../../../formal/Formal/Cap/LocalRespect.lean#L44 "local_respect"), [`verification/extraction/lean/NonosExtraction/CapCoreLifeActorRefinement.lean:75`](../../../verification/extraction/lean/NonosExtraction/CapCoreLifeActorRefinement.lean#L75 "run_local_respect")

### Bounded slices proved as models or of the Rust

- **Boot admission (F-9), a model.** Over every reachable state each admitted capsule has a manifest naming its certificate, verifies under Ed25519 and ML-DSA-65, has an unrevoked certificate inside its window, and asks only caps under it. [`formal/Formal/Boot/AdmitRun.lean:46`](../../../formal/Formal/Boot/AdmitRun.lean#L46 "a_capsule_is_admitted")
- **DMA grants (F-10), a model.** No frame a device reaches is free, a device reaches only its own grant or quarantined frames, and quarantine is never lifted. Not proved of `map_for_caller` or `teardown`. [`formal/Formal/Cap/DmaGrantRun.lean:32`](../../../formal/Formal/Cap/DmaGrantRun.lean#L32 "inv_map")
- **Ed25519 guard (F-11).** An accepted signature has S below L in the model, and the extracted `sc_ge` never fails and is that comparison. [`formal/Formal/Crypto/Ed25519Verify.lean:56`](../../../formal/Formal/Crypto/Ed25519Verify.lean#L56 "accepted_s_lt_l"), [`ScGeRefinement.lean:36`](../../../verification/extraction/lean/NonosExtraction/ScGeRefinement.lean#L36 "sc_ge_refines")
- **Thought pool, Memory recall, agent box (F-14 to F-16), of the Rust.** `write_isolated_rust`, `recall_refines` and `rust_write_own` hold of the extracted code, each with the library calls Aeneas has no model of (`binary_search` and others) as named hypotheses. [`KvIsolateRefinement.lean:35`](../../../verification/extraction/lean/NonosExtraction/KvIsolateRefinement.lean#L35 "write_isolated_rust"), [`GrantRecallRefinement.lean:106`](../../../verification/extraction/lean/NonosExtraction/GrantRecallRefinement.lean#L106 "recall_refines"), [`BoxRulesRefinement.lean:99`](../../../verification/extraction/lean/NonosExtraction/BoxRulesRefinement.lean#L99 "rust_write_own")
- **Receipt chain (F-17), a model.** With BLAKE3 taken as collision-free, two framed receipts with the same link digest share their header and earlier links. [`formal/Formal/Receipt/ChainBind.lean:61`](../../../formal/Formal/Receipt/ChainBind.lean#L61 "chain_binds")
- **NOX contracts (F-20), a hand model of the Vyper.** The fee split sums to the fee exactly and every reachable ledger is solvent. [`formal/Formal/Nox/Fee.lean:64`](../../../formal/Formal/Nox/Fee.lean#L64 "split_sum"), [`formal/Formal/Nox/Solvency.lean:81`](../../../formal/Formal/Nox/Solvency.lean#L81 "reachable_solvent")
- **STARK soundness arithmetic.** Format 8 at its caps reaches 100 provable bits on the summed round errors, with the query-index draw free of bias; these rest on no axiom. [`formal/Formal/Stark/Soundness.lean:183`](../../../formal/Formal/Stark/Soundness.lean#L183 "format8_sum_100"), [`formal/Formal/Stark/IndexBias.lean:85`](../../../formal/Formal/Stark/IndexBias.lean#L85 "sd_le")

### What each theorem rests on

- **`formal/assumptions.json` (F-12).** One entry per headline theorem: 433 entries, of which 291 are hand models naming code (68 with a differential test, the rest assumed), 118 are abstract models naming no code, and 24 are statements for code not on main; 210 carry named hypotheses and 41 rest on no axiom. `verification/lean/assumptions.json` does the same for 916 theorems, and `formal/scripts/assumption_cover.py` refuses a theorem file that neither table reaches. `formal/scripts/assumptions.py` writes it. [`formal/scripts/assumptions.py:32`](../../../formal/scripts/assumptions.py#L32 "assumption")
- **`formal/SCOREBOARD.md` (F-4).** Measured from the symbol table and DWARF of a built x86_64 image: 0 functions refined to a whole-kernel specification, 56 tied by a theorem to the `formal/` model, 761 extracted with a property theorem, 16 functions with a hole. It names the commit it was measured at. [`formal/SCOREBOARD.md:31`](../../../formal/SCOREBOARD.md#L31 "Extracted"), [`formal/scripts/scoreboard.py:436`](../../../formal/scripts/scoreboard.py#L436 "main")
- **Corpus root.** `proof-corpus-root.sh` now hashes every source under `verification/extraction` and `formal/` beside the Lean corpus, so the root the kernel attestation binds to moves with any proof change. F-2 records 198 modules and 1,586 theorems at c0cdb4b79. [`verification/lean/proof-corpus-root.sh:23`](../../../verification/lean/proof-corpus-root.sh#L23 "extraction")
- **Runnable proof crates.** 26 crates under `userland/*_proofs` are new since 0.9.3.5 (among them `elf_loader_proofs`, `shield_pool_proofs`, `city_proofs`, `tide_engine_proofs`), and every crate with a Kani harness must be in the CI matrix or say why not. [`userland/elf_loader_proofs/Cargo.toml:11`](../../../userland/elf_loader_proofs/Cargo.toml#L11 "elf_loader_proofs"), [`nonos-ci/kani_matrix_check.py:48`](../../../nonos-ci/kani_matrix_check.py#L48 "harness_crates")

### STARK attestation

- **Format 8 proofs for kernel and loader slots.** `nonos-stark-enroll` proves the nine gate words as the statement over the depth-8 path, and the kernel gate accepts format 8 per slot, refusing with code 8. The gate still accepts format 7 beside it ([`nonos-boot-measure/src/gate/slot.rs:30`](../../../nonos-boot-measure/src/gate/slot.rs#L30 "ACCEPTED")); enrolment makes format 8 alone. [`nonos-stark-enroll/src/stark/prove8.rs:29`](../../../nonos-stark-enroll/src/stark/prove8.rs#L29 "proof8"), [`src/security/capsule_attest/format.rs:38`](../../../src/security/capsule_attest/format.rs#L38 "Eight")
- **Deterministic enrolment.** The pad seed and the 64 bytes of blinding per proof come from keyed BLAKE3 under an enroll key; a key file group or others can read stops the run. One commit, one key and one input list give one root and one set of trailers. [`nonos-stark-enroll/src/derive.rs:119`](../../../nonos-stark-enroll/src/derive.rs#L119 "pad_seed"), [`nonos-stark-enroll/src/derive.rs:100`](../../../nonos-stark-enroll/src/derive.rs#L100 "refuse_shared")
- **Parallel proving with a cache.** Workers follow `NONOS_JOBS` and a memory budget of 512 MiB a proof; with `NONOS_PROOF_CACHE`, a cached trailer is rechecked before use. [`nonos-stark-enroll/src/stark/budget.rs:32`](../../../nonos-stark-enroll/src/stark/budget.rs#L32 "workers"), [`nonos-stark-enroll/src/stark/cache.rs:31`](../../../nonos-stark-enroll/src/stark/cache.rs#L31 "entry")
- **`verify-exact`.** The seal refuses a transcript slot no shipped capsule fills and a shipped capsule with no slot (PF-5). [`nonos-stark-enroll/src/exact.rs:50`](../../../nonos-stark-enroll/src/exact.rs#L50 "check")
- **NPSB1 proof bundle.** `nonos-proof-bundle` is a `no_std`, allocation-free parser and writer shared by the device and the verifier; its fuzz target requires an accepted bundle to re-encode to the same bytes. `nonos-proof-verify` checks raw device proof entries. [`nonos-proof-bundle/src/parse.rs:71`](../../../nonos-proof-bundle/src/parse.rs#L71 "parse"), [`nonos-proof-verify/src/device.rs:36`](../../../nonos-proof-verify/src/device.rs#L36 "command")
- **NOX profile in `stark-attest`.** An `Fp4` challenge field, FRI with `Fp4` folds and one chained transcript shared by the DEEP checks and FRI, at 32 queries, rate 2^-6 and 16 grinding bits. Its record gives 104.9 provable bits with grinding and 88.9 without (SC-7). The kernel profile keeps `Fp2`. [`stark-attest/crates/stark-core/src/nox_params.rs:29`](../../../stark-attest/crates/stark-core/src/nox_params.rs#L29 "N_QUERIES"), [`stark-attest/bench/soundness-nox.json:10`](../../../stark-attest/bench/soundness-nox.json#L10 "provable"), [`stark-attest/crates/stark-core/src/field/fp4.rs:34`](../../../stark-attest/crates/stark-core/src/field/fp4.rs#L34 "Fp4")

## Changed

- **170 capsules enrolled in 0.11 s.** Every input of the capsule membership statement is public, so each capsule is enrolled at its own slot of a Poseidon tree and the spawn gate folds its v5 path to the root with no STARK to check. On a 4-core machine 170 capsules enrol in 0.11 s, where proving each slot in format 8 took 101 s, and all 170 verify in 0.06 s (commit e677ffcba3); the v1 path is refused everywhere, and only a development image also takes a v4 trailer. Kernel and loader trees stay v4 with a proof. [`nonos-attest-path/src/v5/path.rs:80`](../../../nonos-attest-path/src/v5/path.rs#L80 "verify_v5"), [`src/security/capsule_attest/path.rs:73`](../../../src/security/capsule_attest/path.rs#L73 "verify_v5")
- **Native boot paths for development.** `kernel-native` and `bootloader-native` need `NONOS_ENROLL_PATHS=1`. [`nonos-stark-enroll/src/native.rs:28`](../../../nonos-stark-enroll/src/native.rs#L28 "enroll_native")

## Status and limits

| Row | Status | Row | Status | Row | Status |
|---|---|---|---|---|---|
| F-1 | open | F-9 | partial | F-17 | partial |
| F-2 | built | F-10 | partial | F-18 | open |
| F-3 | built | F-11 | partial | F-19 | open |
| F-4 | built | F-12 | partial | F-20 | partial |
| F-5 | open | F-13 | open | F-21 | partial |
| F-6 | partial | F-14 | partial | F-22 | built |
| F-7 | partial | F-15 | partial | PF-1 to PF-6 | open |
| F-8 | partial | F-16 | partial | S4 (gates) | partial |

- No whole-kernel specification exists (F-5); scheduler, file systems, drivers and the network stack have no abstract model.
- Not covered: multicore beyond the capability core lock (F-8), timing (F-13), cache and TLB management, and DMA and boot admission of the Rust (F-9 and F-10 are models). Every property and its premises: [formal-properties.md](../0.9.4/formal-properties.md) (F-21).
- 18 extraction holes stay trusted: inline assembly, model-specific registers, raw pointers, linker symbols (F-1).
- PF-5: the capsule transcript has 168 slots and 167 trailers. PF-6: a kernel slot proves in 193 ms at 6,720 KiB peak, verified in 28 ms, not yet on the release image.

## Check it yourself

```sh
cd formal && lake build && scripts/check_axioms.sh
bash verification/lean/proof-corpus-root.sh
python3 tools/extraction/regen.py --repo-root .
python3 tools/extraction/module_crate.py --check
python3 tools/ratchets/proof_holes.py
cargo test --release --manifest-path nonos-proof-bundle/Cargo.toml
cargo run --release --manifest-path nonos-stark-enroll/Cargo.toml -- selftest
cargo test --release --manifest-path userland/elf_loader_proofs/Cargo.toml
```
