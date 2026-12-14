# launch_proofs

Host proofs for the capsule launch path in the kernel: the per-launch phase
trace, the admission verify cache, the clock page that libc reads, and the
appearance-epoch bump of the admin push. The kernel and libc sources are
mounted with `#[path]` and run as they run in the kernel, with the
`nonos-launch-trace` feature on, since the kernel builds the trace only with
it ([`Cargo.toml`](Cargo.toml), [`src/lib.rs:20`](src/lib.rs#L20 "path")).
The cache keys are BLAKE3 `pure`, as the kernel builds them. No other crate
depends on it.

## What it holds

| Mount | Kernel or libc source |
|---|---|
| [`launch_trace`](src/lib.rs#L21 "launch_trace") | `src/kernel_core/process_spawn/capsule_spawn/launch_trace/` (line, phase, record, table) |
| [`admission_cache`](src/lib.rs#L36 "admission_cache") | `src/security/admission_cache/` (key, table) |
| [`clock_layout`](src/lib.rs#L48 "clock_layout"), [`clock_reader`](src/lib.rs#L51 "clock_reader"), [`clock_scale`](src/lib.rs#L54 "clock_scale") | the kernel clock page layout and scaling, and the libc reader |
| [`posted_at`](src/lib.rs#L59 "posted_at") | the kernel date of an input post |
| [`src/policy_bump_page.rs`](src/policy_bump_page.rs#L25 "PAGE") | one test page standing in for the kernel clock page under the policy bump |

## What it proves

| File | Property | Cite |
|---|---|---|
| `trace_tests.rs` | every phase is listed once; spans measure from the previous phase reached and sum to the total; a backward clock reads zero, not a wrapped span | [order](src/trace_tests.rs#L29 "order_lists_every_phase_once_by_discriminant"), [sum](src/trace_tests.rs#L64 "spans_sum_to_the_total"), [backward](src/trace_tests.rs#L93 "a_backward_clock_reads_zero_not_a_wrapped_span") |
| `trace_tests.rs` | the trace table completes a launch on its first frame, hands back one it displaces, and drops a launch on exit | [table](src/trace_tests.rs#L136 "the_table_completes_a_launch_on_its_first_frame") |
| `exit_tests.rs` | the exit line carries the status and both clock stamps, as `tools/nonos_records/parse.py` reads them | [exit](src/exit_tests.rs#L32 "a_tool_run_ends_with_its_status_and_both_stamps") |
| `cache_tests.rs` | the cache key is BLAKE3 over length-prefixed parts, every input byte reaches it, and the domain separates keys; a full table lets the oldest go first | [key](src/cache_tests.rs#L48 "the_key_is_blake3_over_length_prefixed_parts"), [full](src/cache_tests.rs#L74 "a_full_table_lets_the_oldest_go_first") |
| `clock_tests.rs` | the libc reader and the kernel writer share one layout; reads during writes are never torn | [layout](src/clock_tests.rs#L37 "reader_and_writer_share_one_layout") |
| `clock_ns_tests.rs` | a counter value reads as the kernel date of an input post at that value | [ns](src/clock_ns_tests.rs#L33 "a_counter_reads_as_the_kernels_date_of_a_post") |
| `clock_epoch_tests.rs` | a bump moves the appearance epoch on by one; publishing the clock leaves it | [epoch](src/clock_epoch_tests.rs#L36 "a_bump_moves_the_epoch_on_by_one_and_the_clock_leaves_it") |
| `policy_bump_tests.rs` | only the appearance id bumps; every other id answers `E_INVAL` and leaves the page as it was | [bump](src/policy_bump_tests.rs#L37 "only_the_appearance_id_bumps_and_every_other_leaves_the_page") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/launch_proofs/Cargo.toml
```

Run on 2026-12-14: 42 tests passed, 0 failed.

## Limits

The `Cargo.toml` header also names the syscall allowlist; no module here
mounts or tests it. Launch timings on a machine are not measured here.
