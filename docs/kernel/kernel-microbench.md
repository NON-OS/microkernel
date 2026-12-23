# In-kernel microbenchmarks

`src/sys/microbench` times a few kernel paths at boot with the CPU time counter and prints each case as one `[UBENCH]` serial line. Every case subtracts the measured cost of the counter itself and reports quantiles rather than a mean. It is compiled in only with the `nonos-bench-micro` feature, which is off by default; an image built without it never runs the cases. Linked from [The kernel](README.md), next to [IPC](ipc.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    init[microkernel_init] -->|nonos-bench-micro| run[microbench run]
    run -->|measure| over[counter overhead]
    run -->|build, validate| ipc[IpcMessage]
    run -->|report| line[UBENCH serial line]
    line -->|reads| console[nonos_console.py]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    class init,run,over,ipc,line ring0
```

## When it runs

`microkernel_init` calls `run` behind `cfg(feature = "nonos-bench-micro")`, after the platform baseline, when the counter frequency and the IPC secret are both up ([`src/kernel_core/init/entry/microkernel_init.rs:73-77`](../../src/kernel_core/init/entry/microkernel_init.rs#L73-L77 "IPC")). `src/sys/mod.rs` declares the module under the same feature ([`src/sys/mod.rs:31-32`](../../src/sys/mod.rs#L31-L32 "nonos-bench-micro")), and `Cargo.toml` defines the feature, off by default ([`Cargo.toml:64-67`](../../Cargo.toml#L64-L67 "microbenchmarks")).

## The cases

`run` uses 1024 rounds per case and two payloads, 64 bytes and 1 KiB ([`src/sys/microbench/run.rs:22-24`](../../src/sys/microbench/run.rs#L22-L24 "ROUNDS")).

| Case | What is timed | Source |
|---|---|---|
| `counter_overhead` | Two back-to-back counter reads; the median is the floor every other case subtracts | [`src/sys/microbench/counter_overhead.rs:27-36`](../../src/sys/microbench/counter_overhead.rs#L27-L36 "measure") |
| `ipc_build_64B`, `ipc_build_1KiB` | `IpcMessage::new`: deriving the channel key and checksumming the payload | [`src/sys/microbench/ipc_message.rs:19-40`](../../src/sys/microbench/ipc_message.rs#L19-L40 "IPC") |
| `ipc_validate_64B`, `ipc_validate_1KiB` | `validate_integrity` of a received message | [`src/ipc/nonos_channel/message.rs:82-85`](../../src/ipc/nonos_channel/message.rs#L82-L85 "validate_integrity") |

The order of the cases and their names are in [`src/sys/microbench/run.rs:31-53`](../../src/sys/microbench/run.rs#L31-L53 "run"). A build or validation that fails is not counted ([`src/sys/microbench/ipc_message.rs:34-37`](../../src/sys/microbench/ipc_message.rs#L34-L37 "Keep")).

## Samples and the report line

`Sample` holds at most 1024 timings in a fixed array, so a case never allocates and never measures the allocator ([`src/sys/microbench/sample.rs:17-31`](../../src/sys/microbench/sample.rs#L17-L31 "fixed")). It sorts by insertion sort, which needs no recursion on a kernel stack ([`src/sys/microbench/sample.rs:44-59`](../../src/sys/microbench/sample.rs#L44-L59 "Sort")), and a quantile is the element at `(used - 1) * numerator / denominator` ([`src/sys/microbench/sample.rs:61-67`](../../src/sys/microbench/sample.rs#L61-L67 "quantile")).

`report` prints count, min, p50, p95 and max in ticks net of the counter overhead, then p50 in nanoseconds from `time_counter_hz`, or 0 when the rate is unknown ([`src/sys/microbench/report.rs:27-44`](../../src/sys/microbench/report.rs#L27-L44 "report")). `run` opens with the overhead and the rate, and closes with `[UBENCH] done` ([`src/sys/microbench/run.rs:32-35`](../../src/sys/microbench/run.rs#L32-L35 "counter_overhead"), [`src/sys/microbench/run.rs:52`](../../src/sys/microbench/run.rs#L52 "done")). The host console tool collects the lines and stops at that marker ([`tools/nonos_console.py:1076-1078`](../../tools/nonos_console.py#L1076-L1078 "UBENCH"), [`tools/nonos_console.py:1132`](../../tools/nonos_console.py#L1132 "done")).

The format is fixed; each value is a decimal number:

```text
[UBENCH] counter_overhead ticks=<n> hz=<n>
[UBENCH] <case> n=<n> min=<n> p50=<n> p95=<n> max=<n> ticks p50_ns=<n>
[UBENCH] done
```

## Figures

The tree holds no dated record of a microbenchmark run on 2026-12-21, so this page gives no figures. The numbers belong to the image and the machine that printed them ([`mk/20-build.mk:1372-1374`](../../mk/20-build.mk#L1372-L1374 "microbenchmarks")). Recorded IPC round trip figures are on [IPC latency](ipc-latency.md).

## Limits

- Only the IPC message build and validation are timed; no case covers a send, a switch or a system call ([`src/sys/microbench/run.rs:40-50`](../../src/sys/microbench/run.rs#L40-L50 "ipc_message")).
- A case keeps at most 1024 samples; more rounds are clipped ([`src/sys/microbench/counter_overhead.rs:29`](../../src/sys/microbench/counter_overhead.rs#L29 "CAPACITY")).
- With an unknown counter rate the nanosecond figure is 0 ([`src/sys/microbench/report.rs:32-33`](../../src/sys/microbench/report.rs#L32-L33 "hz")).

## Check it yourself

```sh
make nonos-mk-bench-micro
make nonos-mk-arm-bench
grep -n "UBENCH" src/sys/microbench/*.rs
```
