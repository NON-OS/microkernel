# Proving the NØNOS kernel core: limits, reproduction and numbers

This page covers what the model leaves out, how to reproduce every result, and the work in numbers.

## What the model leaves out

The README in `formal/` lists every gap. The main ones are these.

The model covers capsules. Kernel-created processes, threads and the Linux
peers the foreign personality supervises are outside it. Threads and
kernel-created processes have an empty grant envelope in the code
([caps_envelope.rs:42](../../src/process/caps_envelope.rs#L42-L47 "envelope")), which is
the safe value, but the model does not describe how they run.

The order in which `preflight::run` composes its checks
([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:30`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L30 "run")), and the signature
loop in `verify/dispatch.rs` ([dispatch.rs:29](../../src/security/capsule_manifest/verify/dispatch.rs#L29 "run")), are transcribed from the source into the model
and not executed on the host. The bit rules they compose are executed by the
tests.

The capability table and the allowlist bitmap are proved on the extracted
code. Three parts of the gate are still held to the model by tests alone:
the loop of `derive` over the slots, the token MAC check, and the binding
checks of the resolver. The same is true of the handlers.

Tokens are modelled by subject, epoch, word and allowlist. Signature, boot
session, ASID and expiry checks are taken to pass for a capsule using its own token.
The MAC of the token is checked once, when its allowlist is derived at install,
and a token that fails the check gets an empty list and permits nothing
([derive.rs:53](../../src/syscall/contract/allowlist/derive.rs#L53 "for_token")). The
per-call check is opt-in. The model mints every token itself and takes the
MAC check to pass.

Device memory, IRQs and the hardware broker are not in the frame model. The
IOMMU proofs in `verification/lean` and the driver tests cover parts of that
ground.

Steps are atomic. Locks, atomics and interleavings across cores are not
modelled.

Capability words are unbounded natural numbers in Lean and `u64` in Rust. The
generator refuses a capability bit at 64 or above
([gen_tables.py:75](../../formal/scripts/gen_tables.py#L75 "bit")), so the two agree on every
bit that exists.

The signature primitive is a parameter. The theorems say that the check ran
and passed. They do not say that Ed25519 or ML-DSA-65 cannot be forged.

## Reproducing the results

```sh
cd formal
lake build                                   # every theorem checks
scripts/check_axioms.sh                      # 24 headline theorems, two axioms
python3 -I scripts/gen_tables.py --check     # tables match the Rust

cd ../userland/kernel_proofs
cargo +nightly-2026-01-16 test formal_model  # the model held to the code

cd ../..
python3 tools/extraction/regen.py --only cap_table      # Charon and Aeneas, no drift
python3 tools/extraction/regen.py --only allowlist
python3 tools/extraction/cap_table_rows.py --check      # one row per syscall
cd verification/extraction/lean
lake build NonosExtraction.CapTableRefinement NonosExtraction.AllowlistRefinement
```

The `formal` job in `.github/workflows/lean.yml` ([lean.yml:141](../../.github/workflows/lean.yml#L141 "formal")) runs the first three on every
pull request and publishes the axiom profile. The `extraction` job in
`.github/workflows/verify.yml` ([`.github/workflows/verify.yml:247`](../../.github/workflows/verify.yml#L247 "extraction")) runs the rest.

## The work in numbers

The counts as the account recorded them on 2 November 2026.

| Item | Count |
|---|---|
| Lean modules in `verification/lean`, before and after | 191, 201 |
| Theorems in `verification/lean`, before and after | 1,503, 1,604 |
| Extraction crates, before and after | 285, 393 |
| Kernel functions extracted to Lean, before and after | 978, 1,176 |
| Theorems in `verification/extraction`, before and after | 2,222, 2,794 |
| Syscalls whose extracted capability check is proved equal to the model | 190 of 190 |
| Theorems in `formal/` | 119 |
| Headline theorems in `formal/`, each on `propext` and `Quot.sound` only | 24 |
| Lines of Lean in `formal/` | 3,700 |
| Syscalls in the generated table | 190 |
| Capability bits in the generated table | 41 |
| Tests in `kernel_proofs/src/formal_model` | 32 |
| Tests in `kernel_proofs` | 2,056 |
| Kernel changes made because of the proofs | 3 (the grant envelope, the W^X refusal, the revoke bound) |
| Kernel changes made so the code could be proved | 1 (`is_allowed` takes a `bool`; behaviour unchanged) |

The model, its tables and its tests are in [`formal/`](../../formal/) and
[`userland/kernel_proofs/src/formal_model/`](../../userland/kernel_proofs/src/formal_model/).
The figures in this account are drawn by `formal/scripts/diagrams.py` from the
same banner and type as the other kernel diagrams.
