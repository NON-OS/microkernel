# Kernel latency against Linux

The method and the Linux harness for three rows of the 0.9.4 table: system
call latency (O-K3), IPC round trip (O-K4) and context switch (O-K5)
([`os.md:13`](../../docs/release/0.9.4/os.md#L13 "O-K3")). The NONOS
figures come from the terminal `bench` builtin; the Linux figures come from
`linux_lat.c` here, which follows the same timing rules so the two columns
differ only in the kernel under them.

## How it works

Both sides time one operation per sample and reduce a run to nearest-rank
percentiles, never a mean.

- Counter: `lfence; rdtsc; lfence` on both sides
  ([`tsc.rs:35`](../../nonos-bench/src/tsc.rs#L35 "read_serialised"),
  [`linux_lat.c:37`](linux_lat.c#L37 "tsc")).
- Overhead: the floor of 512 empty counter pairs, subtracted from every
  sample and saturating at zero
  ([`overhead.rs:38`](../../nonos-bench/src/overhead.rs#L38 "measure"),
  [`linux_lat.c:44`](linux_lat.c#L44 "overhead")).
- Percentile: index `ceil(pct * n / 100) - 1`
  ([`summary.rs:68`](../../nonos-bench/src/summary.rs#L68 "nearest_rank"),
  [`linux_lat.c:58`](linux_lat.c#L58 "rank")).

The probes, side by side:

| Row | NONOS probe | Linux probe |
|---|---|---|
| O-K3 | `mk_getpid` ([`probes.rs:43`](../../userland/capsule_terminal/src/command/builtin/bench/probes.rs#L43 "mk_getpid")) | `syscall(SYS_getppid)`, no vDSO, no libc cache ([`linux_lat.c:83`](linux_lat.c#L83 "SYS_getppid")) |
| O-K4 | call and reply to a peer capsule ([`run.rs:55`](../../userland/capsule_terminal/src/command/builtin/bench/run.rs#L55 "ping")) | one byte out and back through two pipes to a child ([`linux_lat.c:90`](linux_lat.c#L90 "probe_pipe")) |
| O-K5 | two-thread ping-pong, half a round ([`switch.rs:73`](../../userland/capsule_terminal/src/command/builtin/bench/switch.rs#L73 "switch")) | two threads on one CPU handing a futex word back and forth, sample halved ([`linux_lat.c:142`](linux_lat.c#L142 "probe_switch")) |

`reduce.py` reads the Linux lines and the NONOS table and, per row and
kernel, reports the median across runs of the per-run p50 and p99, and the
worst p99. It pools no percentiles: a figure it did not measure is not
printed.

## The O-K5 probe for NONOS

A context switch is measured as a ping-pong, never as a yield: `mk_yield`
with nothing else runnable returns without switching
([`probes.rs:49`](../../userland/capsule_terminal/src/command/builtin/bench/probes.rs#L49 "mk_yield")).
The `switch` row of the terminal `bench` builtin
([`run.rs:61`](../../userland/capsule_terminal/src/command/builtin/bench/run.rs#L61 "switch")):

- Two threads of one capsule and two notifications, A and B. A capsule has
  no call that pins a thread, so the run that takes this row boots with one
  vCPU (`--smp 1`), and the published row says so.
- Thread 1 times one round: `KSIG` on B, then `KWAI` on A. Thread 2 loops
  `KWAI` on B, then `KSIG` on A
  ([`abi/syscalls.toml:211`](../../abi/syscalls.toml#L211 "KSIG"),
  [`abi/syscalls.toml:212`](../../abi/syscalls.toml#L212 "KWAI")).
- One round is two switches; the row prints the round halved, as the Linux
  probe does, named `switch` so `reduce.py` pairs it.
- 1000 rounds of warm-up, then 2048 timed rounds, through `nonos_bench_core`
  like every other probe.

## Comparison kernels

Pinned on 2026-12-21; each is fetched offline-first and checked before a run:

| Kernel | Release | Pin |
|---|---|---|
| Linux | 6.12.123 | `linux-6.12.123.tar.xz` sha256 `392e4f76ff9c70efabf4dc6d35ed340934b8b8c58e1c02fe8e19c53d842d37d5` (cdn.kernel.org `sha256sums.asc`, 2026-12-21) |
| seL4 with sel4bench | 13.0.0 | `seL4/sel4bench-manifest` commit `f62d3758981a0ce77887b5821458472de4f20984`; its `default.xml` pins every project by commit, the kernel at `2249143c73b04c3a0d6d9ecf4055e0c6245772ab` |

`fetch_pins.sh` fetches both and refuses any byte or project that differs
([`fetch_pins.sh:32`](fetch_pins.sh#L32 "sha256sum")).
Both boot as KVM guests on the same host with the same pinning. Each seL4
figure is taken as the sel4bench app reports it: `hardware` for the null
call (O-K3), `ipc` for the call and reply round trip (O-K4), `scheduler` for
the switch (O-K5).

## Method

- Machine: one x86_64 machine for both kernels, named in the evidence with
  its CPU model, microcode and governor (`run_linux.sh` records them).
- Kernels: NONOS from the commit under test, booted as a KVM guest; Linux as
  a KVM guest on the same host with the same vCPU count, memory and pinning,
  and on the bare host. Each Linux kernel version is recorded.
- Pinning: the probe on CPU 2, the peer on CPU 3 where a peer exists; the
  pipe round trip is run on one CPU, as a same-core IPC call is.
- Repetitions, O-K3: 10^6 calls on each kernel. Linux takes them in one
  run; NONOS in 489 runs of 2048 samples
  ([`probes.rs:27`](../../userland/capsule_terminal/src/command/builtin/bench/probes.rs#L27 "SAMPLES")),
  merged by `reduce.py`. The probes stay as they are.
- Repetitions, O-K4 and O-K5: 10 runs per kernel. Linux 10^5 samples per
  run; NONOS 256 per IPC run and 2048 per switch run.
- Reported: median and p99 in cycles, with the TSC rate of the host so a
  reader can turn them into nanoseconds.

## Limits

- A NONOS run prints only its percentiles, so the O-K3 median and p99 of
  NONOS are the medians of 489 per-run figures, not the percentiles of one
  pool of 10^6 samples. The table says so beside the figures.
- The seL4 figures come from sel4bench, not from this harness, so they share
  the hardware and pinning but not the timing code.
- Under KVM, exits and host interrupts land in the tail; the bare host Linux
  run shows how much.

## Check it yourself

```sh
sh benchmarks/os-latency/fetch_pins.sh <pins-dir>
sh benchmarks/os-latency/run_linux.sh <out-dir> 10 2 3
python3 benchmarks/os-latency/reduce.py <out-dir>/linux.txt <nonos-capture>
python3 benchmarks/os-latency/test_reduce.py
```

In NONOS, type `bench` in the Terminal and keep the table it prints.
