# smp_stress_proofs

Host proofs for the pure parts of the SMP stress capsule, [`capsule_smp_stress`](../capsule_smp_stress/README.md): what it counts as a lost or late wake, when a run passes, how it reads its run length, and that every line it prints fits the kernel debug line. The capsule files `line.rs`, `number.rs` and `stall.rs` are mounted by path, so the tests hold the code that runs ([`lib.rs:19`](src/lib.rs#L19 "line")). No other crate depends on it; the flake runs it as `proofs-smp_stress_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it proves

| Property | Test |
|---|---|
| A stall is a wait of a second, which a timed-out wait always is | [`wakes.rs:22`](src/tests/wakes.rs#L22 "a_stall_is_a_wait_of_a_second_which_a_timed_out_wait_always_is") |
| A sleep is late only past its deadline and the margin | [`wakes.rs:29`](src/tests/wakes.rs#L29 "a_sleep_is_late_only_past_its_deadline_and_the_margin") |
| A pass needs every kind of work and no fault | [`wakes.rs:36`](src/tests/wakes.rs#L36 "a_pass_needs_every_kind_of_work_and_no_fault") |
| The run length is the first number on the command line | [`lines.rs:23`](src/tests/lines.rs#L23 "the_run_length_is_the_first_number_on_the_command_line") |
| An hour at a million rounds a second still fits the final line; no line passes its cap | [`lines.rs:32`](src/tests/lines.rs#L32 "an_hour_at_a_million_rounds_a_second_still_fits_the_final_line"), [`:46`](src/tests/lines.rs#L46 "numbers_print_in_decimal_and_a_line_never_passes_its_cap") |

## Run it

```sh
cargo test --manifest-path userland/smp_stress_proofs/Cargo.toml
```

Run on 2026-12-14: 6 passed, 0 failed.

## Limits

- It checks the verdict and the printing, not the stress itself: no threads run and no CPU is woken here. The stress runs only on an image with the capsule.
