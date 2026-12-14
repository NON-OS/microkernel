# broadcast_proofs

Host proofs for the aarch64 broadcast deadline: when a CPU enters an idle state that stops its own timer, its deadline is handed to a shared timer frame, and the frame must wake it on time. The book of sleeping deadlines and the read of the 64-bit count by halves are the kernel files themselves, mounted by `#[path]` ([`src/lib.rs:7`](src/lib.rs#L7 "book"), [`src/lib.rs:10`](src/lib.rs#L10 "halves")). The book runs against a model of a level-triggered timer frame over generated sleep, wake and fire orders, and no CPU is woken late ([`Cargo.toml:4`](Cargo.toml#L4 "broadcast")). 10 tests pass.

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `book` and `halves` from `src/arch/aarch64/timer/broadcast` |
| [`src/model.rs`](src/model.rs), [`src/model_check.rs`](src/model_check.rs) | a world of CPUs and one frame; the check that the frame holds the earliest due and none is past due ([`model_check.rs:17`](src/model_check.rs#L17 "compare")) |
| [`src/book_default.rs`](src/book_default.rs) | `Default` and the const `new` make the same empty book |

## What it proves

| File | Property |
|---|---|
| [`model_tests.rs`](src/model_tests.rs) | no CPU is woken late over 20 000 generated orders ([`model_tests.rs:17`](src/model_tests.rs#L17 "no_cpu_is_woken_late_over_generated_orders")) |
| [`book_tests.rs`](src/book_tests.rs) | the compare is the earliest sleeper; a CPU past the book is refused and changes nothing; a firing takes out exactly the CPUs due ([`book_tests.rs:31`](src/book_tests.rs#L31 "a_firing_takes_out_exactly_the_cpus_due")) |
| [`halves_tests.rs`](src/halves_tests.rs) | a count read by halves lies between the first read and the last ([`halves_tests.rs:8`](src/halves_tests.rs#L8 "a_count_by_halves_lies_between_the_first_read_and_the_last")) |
| [`order_tests.rs`](src/order_tests.rs) | read from the kernel source: the frame holds what the book returned, under its lock, and is off while its compare changes ([`order_tests.rs:47`](src/order_tests.rs#L47 "the_frame_is_off_while_its_compare_changes")) |
| [`handoff_tests.rs`](src/handoff_tests.rs) | a deadline is handed off before the idle state and taken back after; a timer-stop state is entered only with a frame ([`handoff_tests.rs:32`](src/handoff_tests.rs#L32 "a_timer_stop_state_only_with_a_frame")) |
| [`book_default.rs`](src/book_default.rs) | the default book is the one `new` makes ([`book_default.rs:9`](src/book_default.rs#L9 "the_default_book_is_the_one_new_makes_with_no_deadline")) |

## Run it

```sh
cargo test --manifest-path userland/broadcast_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-broadcast_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 10 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The order and hand-off tests read the kernel source as text and check the order of marked lines; they do not execute that code ([`order_tests.rs:6`](src/order_tests.rs#L6 "include_str")).
- The timer frame is a model; no aarch64 hardware or emulator is used.
