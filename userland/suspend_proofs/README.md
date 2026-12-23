# suspend_proofs

Host proofs for the aarch64 powerdown idle path: the suspend context layout on the Rust and assembly sides, the save and resume of `suspend.S` run as a model over every combination of optional parts, the keys kept out of the context, and the order the resume puts things back in. The kernel `layout.rs` is mounted unchanged; `suspend.h` and `suspend.S` are read as text and parsed into operations ([`lib.rs`](src/lib.rs#L2 "powerdown")). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `src/arch/aarch64/idle_states` (1 file) | [`lib.rs:5`](src/lib.rs#L5 "layout") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L2 "powerdown") | Mounts the kernel `layout.rs` and declares the readers and tests |
| [`asm.rs`](src/asm.rs#L2 "suspend"), [`header.rs`](src/header.rs#L2 "suspend") | `suspend.S` cut into save, resume and stay-up paths; the `#define`s of `suspend.h` and `percpu.h` by name |
| [`ops.rs`](src/ops.rs#L2 "register"), [`model.rs`](src/model.rs#L2 "against") | Each assembly line as a save to or restore from an offset under a FLAGS bit, run against a context whose slots remember which register they hold |

## What it proves

- [`model_tests.rs`](src/model_tests.rs#L2 "combination") (3 tests): over every FLAGS combination, each saved register comes back from its own slot, nothing unsaved is put back, and a call that stayed up returns exactly the callee-saved registers
- [`layout_tests.rs`](src/layout_tests.rs#L2 "suspend") (3 tests): every slot is a distinct word inside the context with Q0 to Q31 16-aligned at the end, and Rust and the header agree on every value
- [`keys_tests.rs`](src/keys_tests.rs#L2 "register") (3 tests): the save never reads a key register, the resume loads keys only from the per-CPU block that TPIDR_EL1 names, and the context is a kernel static with no key field
- [`order_tests.rs`](src/order_tests.rs#L2 "context") (5 tests): the context reaches memory before the call, is checked before anything is restored, translation comes first and the key before EnIA, and a lost resume shuts every CPU out of powerdown; what EL0 may use of the timer and debug is written whole
- [`resume_map_tests.rs`](src/resume_map_tests.rs#L2 "Powerdown") (2 tests): powerdown states are enabled only after a full pass of the boot check over the resume stub; the walk itself is in `boot_tables_proofs`

## Run it

```sh
cargo test --manifest-path userland/suspend_proofs/Cargo.toml
```

Run here on 2026-12-23 with `--offline` and a scratch `CARGO_TARGET_DIR`: 16 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The assembly is parsed and modelled, not executed; no test runs `suspend.S` on an aarch64 core or through PSCI firmware.
- Cache maintenance and the firmware side of `CPU_SUSPEND` are outside the model.
- x86_64 and riscv64 idle paths are not covered.
