# idle_proofs

Host proofs for aarch64 CPU idle states: how a PSCI `power_state` is read,
which state a CPU enters for a given wait, and the order the idle path keeps.
The kernel files `src/arch/aarch64/idle_states/{format,rules,select}.rs` and
the FDT idle types, and `src/arch/aarch64/timer/preemption/{rest,rest_rule}.rs`
on a model timer (`bench.rs`), are mounted with `#[path]` beside each other, as in the
kernel, so the tests run that code ([`src/lib.rs:6`](src/lib.rs#L6 "format")).
No other crate depends on it.

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L6 "format") | the kernel mounts, and an `arch` shim module that gives `select.rs` its `crate::arch` path |
| `src/*_tests.rs` | the tests, one concern per file |

## What it proves

| File | Property | Cite |
|---|---|---|
| `format_tests.rs` | a `power_state` is standby exactly when its StateType bit is clear: bit 16 in the original format, bit 30 in the extended one | [format](src/format_tests.rs#L8 "only_the_state_type_bit_decides") |
| `select_tests.rs` | `pick` follows a plain statement of the rule over many generated CPUs | [select](src/select_tests.rs#L41 "pick_follows_the_rule") |
| `edge_tests.rs` | at the edges: the deepest state allowed, the budget to the microsecond, only states it can record | [edges](src/edge_tests.rs#L14 "the_edges") |
| `owner_tests.rs` | the owner of the broadcast timer frame never stops its timer or powers down, from any tree | [owner](src/owner_tests.rs#L12 "the_owner_is_never_allowed_either") |
| `rest_rule_tests.rs`, `rest_tests.rs` | an idle CPU other than the boot CPU puts its tick off by at most 100 ms, comes back on the grid it left, and counts each tick slept through once as idle time | [rest](src/rest_tests.rs#L31 "the_ticks_slept_through_are_idle_time_and_the_grid_is_kept") |
| `stand_in_tests.rs` | with the boot CPU masked, the first CPU online after it looks at the sleepers every two ticks while the others rest, and interrupts without work do not put the tick of a CPU past the end of its rest | [stand-in](src/stand_in_tests.rs#L37 "one_cpu_looks_at_the_sleepers_every_two_ticks") |
| `stand_in_tick_tests.rs` | that CPU counts its rest from its last tick, whatever work or interrupt came since | [last tick](src/stand_in_tick_tests.rs#L10 "work_after_its_tick_does_not_keep_the_stand_in_from_the_next_look") |
| `order_tests.rs` | from kernel source: `CPU_SUSPEND` entered masked, a refusal remembered, the wake taken behind an ISB, the format known before any state is used | [order](src/order_tests.rs#L23 "suspend_is_entered_masked_and_its_wake_taken") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/idle_proofs/Cargo.toml
```

Run on 2027-01-02: 23 tests passed, 0 failed.

## Limits

`order_tests.rs` checks the order the source is written in, not what a CPU
does. Wake latency and power saved are not measured here. The aarch64 PSCI
platform is described on the [platform state page](../../docs/architectures/platform-state.md).
