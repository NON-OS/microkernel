# bench_switch_proofs

Host proofs of the `switch` probe of the Terminal `bench` builtin, the
context switch as a ping-pong of two threads over two notifications
(`benchmarks/os-latency/README.md`, the O-K5 probe). The probe file is the
shipping source, mounted by `#[path]`
([`src/lib.rs:24`](src/lib.rs#L24 "path")); only the calls under it are a
[stand-in](libc_shim/README.md), whose notifications are host condition
variables and whose worker seat is a host thread, so the rounds run on two
real threads.

## What it proves

| Test | Property |
|---|---|
| [`a_run_plays_every_round_and_leaves_no_slot`](src/lib.rs#L48 "a_run_plays_every_round_and_leaves_no_slot") | a run takes every sample, stops its partner and frees both slots, so a second `bench` in the same Terminal runs too |
| [`a_partner_that_never_answers_is_reported_within_seconds`](src/lib.rs#L61 "a_partner_that_never_answers_is_reported_within_seconds") | a partner that never answers is said, not measured, and costs one wait rather than one per round ([`switch.rs:63`](../capsule_terminal/src/command/builtin/bench/switch.rs#L63 "round")) |
| [`no_notification_starts_no_thread_and_keeps_no_slot`](src/lib.rs#L74 "no_notification_starts_no_thread_and_keeps_no_slot") | when a notification cannot be made, no thread starts and no slot is kept |

## Limits

The host scheduler is not the kernel one, so the numbers taken here mean
nothing; only the protocol is proved. The row is a switch on one CPU only
on a machine booted with one, which the run that publishes it states.

## Check it yourself

```sh
cargo test --manifest-path userland/bench_switch_proofs/Cargo.toml
```
