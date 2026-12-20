# NONOS verification

What NONOS checks about its own code, in four layers here and more in the
tree. The full inventory, with counts and what each piece does not cover, is
[Proving the kernel](../docs/overview/proving-the-kernel.md), and every command to run the checks again is [Reproduce the proofs](../docs/build/reproduce-the-proofs.md).

## 1. Runnable proofs

A host crate that includes the **real capsule source** via `#[path]` (only the
syscall clock is shimmed) and executes it with `cargo test`:

- **Store operations**: mkdir-p, chmod enforcement, truncate zero-fill,
  recursive copy/rmdir, fd reindex, child counts, usage, mtime.
- **Path security**: canonicalization and the `/capsules` read-only guard,
  including slash-smuggling.
- **Protocol codec**: hostile/malformed input handling.
- **Caller attestation**: userspace impersonation is rejected.
- **File-manager logic**: listing parse, dedup, type classification.
- **Wire parser proofs**: Ethernet, IPv4, and UDP parser bounds and round trips.
- **Fuzz proofs**: millions of structured and random inputs asserting the
  parsers never panic and never violate their invariants (no-impersonation,
  path canonicalization).

Writing these already found and fixed real bugs (directory dedup, dotfile
classification). Run:

```sh
cd userland/fs_proofs
cargo test --release
```

Run it inside `nix develop`. `nix flake check` runs this crate and every other
`userland/*_proofs` crate, as `proofs-<crate>`.

## 2. Kani

`userland/fs_proofs/src/kani_proofs.rs` proves, over every input (bounded), that
the untrusted-input surfaces are **panic-free and UB-free**, plus the
**authority** theorem (no userspace impersonation) and the **canonicalization**
theorem (every normalized path is rooted and slash-clean). It also proves
bounded Ethernet, IPv4, and UDP parser payload bounds. Run:

```sh
cd userland/fs_proofs
cargo kani --output-format terse
```

## 3. Verus

`verification/verus` proves theorems about the capability bit operations,
page-table permission encoding and IPC message length guards, as restated in
its spec functions. It includes no kernel file, so a kernel change does not
reach it. Run:

```sh
cd verification/verus
verus --crate-type=lib src/lib.rs
```

## 4. Lean: the specification and the extraction

`lean/` holds the Lean specification of the rules of the kernel. `extraction/`
ties it to the code: Charon lowers the shipped Rust, included by `#[path]`,
to its compiler IR, Aeneas turns that into Lean, and the refinement modules
in `extraction/lean/NonosExtraction` prove the extracted functions compute
what the specification says. A kernel change shows up as a diff in the
generated Lean, which the drift checks fail on. The capability core
whole-system model, which the extracted core refines, is in
[`formal/`](../formal/README.md), with its open targets in
[`formal/proof-targets.md`](../formal/proof-targets.md).

- [The extraction](extraction/README.md): the pipeline, its pins and its scope.
- [The verification map](MAP.md), [binding the proof corpus into the boot attestation](design/stark-lean-binding.md)
  and [the paper](research/nonos-verification.md) on the layered refinement.
- The hand-written extraction crates each have a README, and the generated
  families [`module`](extraction/module/README.md), [`tree`](extraction/tree/README.md)
  and [`sweep`](extraction/sweep/README.md) list which refinement module proves
  which crate.
- `extraction/proof-holes.txt` lists each extracted body Aeneas could not
  translate; `tools/ratchets/proof_holes.py` holds the list to what is found
  and lets it only shrink.

## What is and is not tied to the code

The runnable proofs and Kani compile the shipped source through `#[path]`, so
a change to that source reaches them. Verus restates the kernel bit
operations and rules in its own spec functions, so it proves the restatement,
and a drift between the two is not caught there. The Lean specification in
`lean/` is tied to the code by extraction for some modules, by proof crates for
others, and not at all for the rest; `lean/REFINEMENT.md` names which.

## CI

`.github/workflows/verify.yml` runs `nix flake check`, which holds every proof
crate tests (on Linux evaluated in one job and built in eight shards), and
separate jobs for Kani (`kani` on `fs_proofs`, `proof-crates-kani` on
fifteen more crates, `nonos-attest-path` and the loader `boot_proofs`),
Verus, the Lean specification and the extraction.
`.github/workflows/lean.yml` builds the Lean specification again and fails on
any `sorryAx` in its axiom profile.
