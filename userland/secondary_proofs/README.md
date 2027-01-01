# secondary_proofs

Host proofs for the aarch64 secondaries that take processes: which registers of a CPU are compared with those of the boot CPU, and the idle loop both architectures run, over ten model cores numbered as those of an M5. The kernel files are mounted by `#[path]` ([`smp/mod.rs`](src/smp/mod.rs#L6 "aarch64.rs"), [`arch/mod.rs`](src/arch/mod.rs#L26 "user_cpu")). No other crate depends on it; the flake runs it as `proofs-secondary_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

The model has no tick. A wait ends for an interrupt that is pending and for nothing else, so a wake that is lost is a process that never runs, and the test fails instead of passing late ([`userland/secondary_proofs/src/machine.rs:103`](src/machine.rs#L103 "wait_for_interrupt")).

## What it proves

| Property | Test |
|---|---|
| Each compared register refuses alone, by its own name and bits, and one that is missing refuses like one too many | [`record_tests.rs`](src/record_tests.rs#L43 "a_bit_the_boot_cpu_does_not_have_refuses_by_name") |
| A CPU open to less than the boot CPU runs; wrong vectors or a wrong kernel key refuse whatever the boot CPU says | [`record_tests.rs`](src/record_tests.rs#L66 "a_cpu_as_open_as_the_boot_cpu_runs_and_one_with_wrong_vectors_never") |
| The bits of CPACR_EL1 that follow the task, and ID fields no user code depends on, decide nothing | [`record_tests.rs`](src/record_tests.rs#L75 "what_follows_the_task_or_is_not_used_decides_nothing") |
| SVE stays with EL1 whatever CPACR_EL1 held, and no other field of it changes | [`record_tests.rs`](src/record_tests.rs#L91 "sve_is_for_el1_alone_whatever_the_reset_left") |
| All nine secondaries hold a process at the same time, and go idle after it | [`loop_tests.rs`](src/loop_tests.rs#L51 "every_secondary_runs_a_process_at_the_same_time") |
| The four performance cores are woken first | [`loop_tests.rs`](src/loop_tests.rs#L68 "a_performance_core_is_woken_first") |
| Background work is offered to the efficiency cores first, and to the performance cores once none is idle | [`wake_order_tests.rs`](src/wake_order_tests.rs#L37 "background_work_takes_them_last_and_still_takes_them") |
| A core that differs takes nothing, never claims to be idle, and says once what differs | [`loop_tests.rs`](src/loop_tests.rs#L79 "a_core_that_differs_takes_nothing_and_says_what_differs") |
| Nothing is taken before the boot CPU has published its record | [`loop_tests.rs`](src/loop_tests.rs#L105 "nothing_is_taken_before_the_boot_cpu_has_said_what_it_holds") |
| Work queued between the look at the queue and the halt is taken, on each core | [`race_tests.rs`](src/race_tests.rs#L11 "work_queued_between_the_look_and_the_halt_is_taken") |
| 20000 processes queued by four threads run once each | [`race_tests.rs`](src/race_tests.rs#L27 "each_of_many_processes_runs_once_on_some_core") |

## Run it

```sh
cargo test --manifest-path userland/secondary_proofs/Cargo.toml
```

Run on 2026-12-24: 11 passed, 0 failed.

## Limits

- The cores are threads of the host, whose memory order is stronger than that of an aarch64 CPU. The order of the idle mark and the queue rests on the lock of the queue, which both sides take.
- The values compared are model values. Reading them on a CPU (`read.rs`) stands outside the model, and nothing here ran on an M5.
