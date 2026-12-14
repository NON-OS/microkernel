# el0_switch_proofs

Host proofs for the aarch64 task switch taken when an IRQ returns to EL0
(ledger item C-45 in [`Cargo.toml`](Cargo.toml)). Most tests read the kernel
source under `src/arch/aarch64` and `src/process/scheduler` and hold it to the
order and settings it must keep; one module mounts the shared entry-stack rule
and runs it ([`src/lib.rs:7`](src/lib.rs#L7 "el0_return_tests")). No other
crate depends on it.

## What it holds

| File | Role |
|---|---|
| [`src/source.rs`](src/source.rs#L4 "raw") | reads a kernel file, strips comments, checks that marks appear in order |
| [`src/entry_stack_tests.rs`](src/entry_stack_tests.rs#L17 "aarch64_and_riscv64_enter_on_a_sixteen_byte_boundary") | mounts `src/arch/context/entry_stack.rs` and runs it |
| the other `*_tests.rs` files | source-order checks, one concern per file |

## What it proves

| Property | Cite |
|---|---|
| The aarch64 kernel is built without FP/SIMD: the target spec turns off `neon` and `fp-armv8`, C gets `-mgeneral-regs-only` | [softfloat](src/softfloat_tests.rs#L8 "rust_and_c_leave_the_vector_registers_alone") |
| Only the save and restore routines name the vector registers | [saving routines](src/softfloat_tests.rs#L26 "only_the_saving_routines_may_name_them") |
| The switch at IRQ return runs after the interrupt is finished and only from EL0 | [el0 return](src/el0_return_tests.rs#L8 "switched_only_from_el0_after_the_interrupt_is_done") |
| FP/SIMD state and TPIDR_EL0 are saved before the task is requeued, at both switches | [switch out](src/switch_out_tests.rs#L8 "kept_before_requeued_at_both_switches") |
| A kernel context resumes ahead of an older user snapshot on the CPU that takes the task up | [switch in](src/switch_in_tests.rs#L8 "a_kernel_context_wins_over_a_user_snapshot") |
| SME is saved before the FP/SIMD save and restored after the FP/SIMD restore | [sme order](src/sme_order_tests.rs#L12 "the_switch_moves_sme_around_the_fp_simd_state") |
| The periodic aarch64 tick wakes sleepers past their deadline | [timer wake](src/timer_wake_tests.rs#L9 "the_aarch64_tick_wakes_the_sleepers_past_their_deadline") |
| The first EL0 stack pointer is 16-byte aligned on aarch64 and riscv64, 8 below the boundary on x86_64 | [entry stack](src/entry_stack_tests.rs#L17 "aarch64_and_riscv64_enter_on_a_sixteen_byte_boundary") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/el0_switch_proofs/Cargo.toml
```

Run on 2026-12-14: 18 tests passed, 0 failed. The tests read paths relative
to the crate directory, so cargo must run them from there, as
`--manifest-path` does.

## Limits

Source-order checks prove that the code is written in a given order, not
that the CPU executes it so. Register contents across a real switch are held
by the aarch64 boot cells, such as `proof-sme`, described on the
[aarch64 page](../../docs/architectures/aarch64.md).
