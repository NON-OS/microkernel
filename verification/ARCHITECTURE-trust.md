# Verification architecture: reproducing and trust

Part of [the verification architecture](ARCHITECTURE.md): the commands that
check each layer, and the tools and inputs a reader trusts in relying on the
results.

## Reproducing the proofs

Each layer is checked independently.

```sh
# Runnable proofs and fuzzing (host)
for c in crypto_proofs net_proofs kernel_proofs driver_proofs usb_proofs \
         fs_proofs stark_proofs nvme_proofs usb_msc_proofs \
         virtio_net_proofs xhci_proofs virtio_blk_proofs e1000_proofs \
         rtl8139_proofs; do
  ( cd userland/$c && cargo test --release )
done
( cd nonos-bootloader/boot_proofs && cargo test --release )

# Kani, all-input model checking
( cd userland/kernel_proofs && cargo kani )

# Verus, deductive proofs on Rust
( cd verification/verus && verus --crate-type=lib src/lib.rs )

# Lean, specification theorems
( cd verification/lean && lake build )
```

The Lean job runs in CI on every push and reports success only when `lake
build` reports zero errors. The runnable, Kani and Verus checks are not CI
gates; the commands above reproduce them, and a proof that does not run in CI
is only as current as its last run.

## What you must trust

A proof reduces trust; it does not eliminate it. To rely on these results you
trust the following, and nothing about a hand-written model of the code.

- The four checkers, each to be sound for the property it reports: `cargo test`
  to run the tests as written, Kani and its CBMC backend to model-check within
  the stated bound, Verus and its SMT backend to be a sound proof checker, and
  Lean 4 to be a sound proof kernel. Each is pinned to a specific version in the
  continuous integration workflow.
- That the `#[path]` inclusion pulls the source that ships. The proof crates
  include files from `src/` and the capsules by relative path, not a copy, so a
  divergence between the proved code and the built code is a build error rather
  than a silent difference.
- The small set of shims, named in each crate: the syscall clock, the RNG used
  only by signing and key generation and never by verification, the TPM and
  NVRAM write in the boot proofs, and the entropy source. No verification path
  depends on a shimmed value.
- The standard vectors, taken from the cited RFC and NIST documents.
