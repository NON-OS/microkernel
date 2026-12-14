# nonos-bench

`nonos_bench_core` is the cycle-counter reduction shared by the kernel and the terminal capsule, so both report the same statistics about the same machine ([`Cargo.toml:4`](Cargo.toml#L4 "kernel")). It is `no_std`, allocates nothing and has no dependencies ([`src/lib.rs:41`](src/lib.rs#L41 "no_std")). It guarantees three things: every counter read is fenced, the cost of the reads is measured and subtracted, and a run is reduced to nearest-rank percentiles and a maximum, never a mean ([`src/lib.rs:28`](src/lib.rs#L28 "mean")).

Users: the kernel sample reducer ([`src/sys/bench/measure/sample.rs:21`](../src/sys/bench/measure/sample.rs#L21 "nonos_bench_core")), the terminal `bench` builtin ([`run.rs:19`](../userland/capsule_terminal/src/command/builtin/bench/run.rs#L19 "nonos_bench_core")), and the host build of `demo_screen_proofs` ([`Cargo.toml:47`](../userland/demo_screen_proofs/Cargo.toml#L47 "nonos_bench_core")). The root manifest names it at [`Cargo.toml:1591`](../Cargo.toml#L1591 "nonos_bench_core").

## How it works

`measure` times the body once per slot of a caller-owned buffer, subtracts the overhead, sorts, and reduces ([`src/run.rs:35`](src/run.rs#L35 "measure")). Warm-up iterations are not dropped; they land in the tail ([`src/run.rs:31`](src/run.rs#L31 "Warm-up")).

[`src/run.rs:35-44`](src/run.rs#L35 "measure")
```rust
pub fn measure<F: FnMut()>(buf: &mut [u64], overhead: Overhead, mut body: F) -> Summary {
    for slot in buf.iter_mut() {
        let a = read_serialised();
        body();
        let b = read_serialised();
        *slot = overhead.correct(b.saturating_sub(a));
    }
    sort(buf);
    Summary::from_sorted(buf, overhead.cycles)
}
```

- The counter is read as `lfence; rdtsc; lfence` on x86_64; other targets return 0, so a host build never times anything ([`src/tsc.rs:45`](src/tsc.rs#L45 "lfence"), [`src/tsc.rs:57`](src/tsc.rs#L57 "host")).
- Overhead is the floor of empty-body pairs, not the median, and correction saturates at zero ([`src/overhead.rs:38`](src/overhead.rs#L38 "measure"), [`src/overhead.rs:56`](src/overhead.rs#L56 "correct")).
- Percentiles use index `ceil(pct * n / 100) - 1` in integers, clamped at the top; an empty run reports zeros ([`src/summary.rs:68`](src/summary.rs#L68 "nearest_rank"), [`src/summary.rs:48`](src/summary.rs#L48 "from_sorted")).

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | crate rules and re-exports |
| [`src/tsc.rs`](src/tsc.rs) | `read_serialised`, the fenced counter read |
| [`src/overhead.rs`](src/overhead.rs) | `Overhead`, calibration against an empty body |
| [`src/run.rs`](src/run.rs) | `measure`, one timed run |
| [`src/sort.rs`](src/sort.rs) | insertion sort with no scratch memory |
| [`src/summary.rs`](src/summary.rs) | `Summary`: p50, p95, p99, max, overhead |

## Run it

The crate holds no tests of its own. A build check:

```sh
cargo build --manifest-path nonos-bench/Cargo.toml
```

The kernel microbenchmarks are behind the `nonos-bench-micro` feature ([`Cargo.toml:67`](../Cargo.toml#L67 "nonos-bench-micro")).

## Limits

- Only x86_64 reads a real counter; on other targets `read_serialised` returns 0 ([`src/tsc.rs:55`](src/tsc.rs#L55 "target_arch")).
- `rdtscp` is not used, and no conversion to nanoseconds happens here; the kernel does that when the counter rate is known ([`src/sys/bench/measure/sample.rs:18`](../src/sys/bench/measure/sample.rs#L18 "nanosecond")).
- Counter reads are unprivileged only because no shipped profile sets `CR4.TSD` ([`src/tsc.rs:30`](src/tsc.rs#L30 "TSD")).
