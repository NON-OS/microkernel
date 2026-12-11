# nonos-launch-bench

Times the admission phases of a capsule launch on the host, on the committed
capsules and fixtures. It is a measuring tool; nothing in the image uses it.

```
cargo run --release --manifest-path tools/nonos-launch-bench/Cargo.toml -- [REPO_ROOT]
```

It prints one table per phase: what was timed, how many inputs, and the
median and p90 over the repeats. Every figure is labelled `host`.

| phase | what is timed |
|---|---|
| admission | certificate and manifest checks on every committed capsule, cold and warm |
| stark | `capsule_attest::path::verify_against` on the committed STARK fixture |
| image | the whole-image hash a spawn takes, on BusyBox and catalogue sizes |
| gate | the syscall gate host-side checks |
| clock | x86_64 libc clock-page read against the host portions of MkTimeMonotonic |
| ring | a `nonos_surface` record sent and received, and bells per stream |
| ipc | an endpoint call and reply, and a one-way send, through the capability core (`src/capabilities/core`) |

It mounts the kernel and the sources of libc for each phase (`src/crypto`,
`src/syscall` and the rest), so the timed code is the code that ships. The
capability core is mounted by the library of the crate (`src/lib.rs`), public, so
the binary uses it with nothing left unused. The recorded figures are in
[docs/kernel/ipc-latency.md](../../docs/kernel/ipc-latency.md).

## Build and test

```
cargo build --release --manifest-path tools/nonos-launch-bench/Cargo.toml
cargo test --manifest-path tools/nonos-launch-bench/Cargo.toml
```

The `tools/nonos-launch-bench` lane builds the host tool and checks that
missing capsule inputs stop the run before timing begins.

## Limits

Host figures only: no trap into the kernel, no guest memory, no other load.
They rank changes against each other; they are not boot or launch times on
hardware. A missing input exits 2 and names it.
