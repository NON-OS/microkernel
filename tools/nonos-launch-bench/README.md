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
capability core and the kernel Ed25519 (`src/crypto/asymmetric/ed25519`, with
the kernel SHA-512 and constant-time helpers it reaches) are mounted by the
crate library (`src/lib.rs`), public, so the binary uses them with nothing
left unused. Ed25519 verification in every phase is the kernel scheme, not
the `userland/nonos_ed25519` copy; `tests/kernel_ed25519.rs` runs RFC 8032
test 1 through it. ML-DSA-65 is `nonos-mldsa65`, over the pinned PQClean
source the kernel compiles behind its own wrapper. The recorded figures are in
[docs/kernel/ipc-latency.md](../../docs/kernel/ipc-latency.md).

## Build and test

```
cargo build --release --manifest-path tools/nonos-launch-bench/Cargo.toml
cargo test --manifest-path tools/nonos-launch-bench/Cargo.toml
```

The `tools/nonos-launch-bench` lane builds the host tool and checks that
missing capsule inputs stop the run before timing begins.

The same build carries one more test, `src/agree` (row F-9): the kernel
certificate and manifest checks and the offline verifier of
`nonos-sign/src/verify`, which verify.nonos.software runs, take every vector
of `nonos-sign/tests/vectors/release-0.9.4.json` back into its chain (the
trust anchor policy, the certificate, the manifest) and must give one
verdict each, with and without a clock: accept or refuse, and on refusal
the same rule. The kernel side takes the payload digest, triple, endpoints
and grant the manifest declares, so only the signed chain decides. The
`ed25519_edge` group of the same file, the edge cases of the Ed25519 rule of
NKA-2026-169 under a test key (`nonos-sign/tests/vectors/edge.py`), goes
through the kernel signature dispatch and the nonos-sign one, and both must
give the verdict of the rule on each of its 33 vectors.

## Limits

Host figures only: no trap into the kernel, no guest memory, no other load.
They rank changes against each other; they are not boot or launch times on
hardware. A missing input exits 2 and names it.
