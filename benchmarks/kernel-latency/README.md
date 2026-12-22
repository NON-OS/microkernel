# Kernel latency against Linux

The method and the Linux side of the system call, IPC and boot time parts
of the CMP-KRN row of the 0.9.4 release table: the calls the booted NONOS
figures time, timed the same way on Linux on the same machine, under the
same virtualisation, and the time from kernel entry to the first user
process on each.

## How it works

The NONOS side exists already. `userland/capsule_spawn_proof/latency.sh`
boots a development image under KVM
([`userland/capsule_spawn_proof/latency.sh:40`](../../userland/capsule_spawn_proof/latency.sh#L40 "nix run"))
and prints two figures: an endpoint call and its reply between two threads
of one process
([`userland/capsule_spawn_proof/src/latency/ipc.rs:57`](../../userland/capsule_spawn_proof/src/latency/ipc.rs#L57 "call_reply")),
and MkGetPid through the whole system call gate
([`userland/capsule_spawn_proof/src/latency/gate.rs:26`](../../userland/capsule_spawn_proof/src/latency/gate.rs#L26 "getpid")).

This crate is the Linux side, one case beside each NONOS case
([`benchmarks/kernel-latency/src/lib.rs:53`](src/lib.rs#L53 "CASES")):

| Linux case | Beside the NONOS case | What one round is |
|---|---|---|
| syscall gate (getpid) | syscall gate (MkGetPid) | one raw getpid, no libc in front of it |
| futex call and reply | ipc call and reply | the client hands a message over and sleeps on a futex, the server wakes, echoes it and sleeps |
| futex call and reply, one CPU | none | the same, both threads pinned to CPU 0 |
| futex call and reply, two CPUs | none | the same, the client on CPU 0 and the server on CPU 1 |
| pipe call and reply | ipc call and reply | 8 bytes written down one pipe and echoed back up another |

The futex case is the fair one against the endpoint call: each side sleeps
in the kernel until the other wakes it, as a NONOS server waits in KRCV
([`benchmarks/kernel-latency/src/futex.rs:58`](src/futex.rs#L58 "serve")).
The pipe case is the figure other Linux comparisons publish.

Both sides time each round alone with the same code. The clock is the
NONOS file itself, mounted by path
([`benchmarks/kernel-latency/src/lib.rs:25`](src/lib.rs#L25 "clock.rs")): the
TSC scaled to nanoseconds against the monotonic clock over 200 ms
([`userland/capsule_spawn_proof/src/latency/clock.rs:55`](../../userland/capsule_spawn_proof/src/latency/clock.rs#L55 "calibrate")).
Each case runs 2,000 rounds untimed, then 2,000 timed, and reports the p50
and p90 by the NONOS index rule
([`benchmarks/kernel-latency/src/stats.rs:23`](src/stats.rs#L23 "spread"),
[`userland/capsule_spawn_proof/src/latency/mod.rs:32`](../../userland/capsule_spawn_proof/src/latency/mod.rs#L32 "spread")).
Every reply is checked against its call, so a refused step is never timed
as a fast one.

`run.py` runs three systems in turn, five times each by default:

- Linux on the host, the program run directly;
- Linux in a KVM guest, the program as init of an initramfs
  ([`benchmarks/kernel-latency/initramfs.py:100`](initramfs.py#L100 "build")),
  linked static where it can be, else with the libraries `ldd` names and
  the loader at the path its own ELF header names
  ([`benchmarks/kernel-latency/initramfs.py:77`](initramfs.py#L77 "needs"));
- NONOS in a KVM guest, through `latency.sh`.

The two guests share the QEMU of the flake (`pkgs.qemu`), its accelerator
and CPU model ([`tools/nonos_qemu/machine.py:26`](../../tools/nonos_qemu/machine.py#L26 "accel")), q35, 4 GB and 4 CPUs
([`benchmarks/kernel-latency/runs.py:45`](runs.py#L45 "linux_runs")). The
Linux kernel is `pkgs.linuxPackages.kernel` of the nixpkgs the flake
locks, the kernel the llama.cpp guest boots
([`tools/nix/llama-guest.nix:22`](../../tools/nix/llama-guest.nix#L22 "kernel")).

The table takes, per system and case, the median of the p50 of each boot
and of the p90 of each boot, with the range of each, and counts a boot
that failed a case or lost it
([`benchmarks/kernel-latency/src/summary.rs:64`](src/summary.rs#L64 "table")).
`summary.md` heads it with the commit, date, CPU model, kernels, QEMU, NONOS
image sha256 and the TSC rate each system measured over 200 ms ([`benchmarks/kernel-latency/src/tsc.rs:36`](src/tsc.rs#L36 "hz_over")),
and ends with every failure: a run that did not run, with why, a log with no latency line, and
every line that says FAIL, the run then ending non-zero ([`benchmarks/kernel-latency/failures.py:40`](failures.py#L40 "section")).

The boot figure is read on the clock of each kernel
([`benchmarks/kernel-latency/src/boot.rs:44`](src/boot.rs#L44 "first_user_ms")).
Linux: the boot clock its init reads before it does anything else, then
its kernel log with times; the summary lists its longest gaps ([`benchmarks/kernel-latency/bootlog.py:27`](bootlog.py#L27 "gaps")). NONOS:
the `init_enter_userspace` mark
([`src/kernel_core/init/entry/microkernel_main.rs:76`](../../src/kernel_core/init/entry/microkernel_main.rs#L76 "init_enter_userspace"))
less the `kernel_entry` mark ([`src/boot/main/core_init/init_core_systems.rs:36`](../../src/boot/main/core_init/init_core_systems.rs#L36 "kernel_entry")),
so the origin of its uptime counter drops out.

Each run also takes the probes of rows O-K3 to O-K5, those of
[`../os-latency`](../os-latency/README.md) built and run unchanged, with
the samples and CPUs its method sets
([`benchmarks/kernel-latency/oslat.py:33`](oslat.py#L33 "PROBES")): on the
host, and in the guest as `/oslat` after the cases
([`benchmarks/kernel-latency/src/guest_oslat.rs:33`](src/guest_oslat.rs#L33 "run")).
Its own `reduce.py` makes a second table, per system, in cycles: counter
overhead subtracted, nearest-rank p50 and p99, the median across runs and
the worst p99
([`benchmarks/kernel-latency/oslat.py:63`](oslat.py#L63 "table")).

## Limits

- The program is x86_64 only: a register convention never run is a guess.
- The cases beside NONOS leave thread placement to each scheduler, part of
  what each kernel costs. The two pinned futex cases split the cost of a
  wake across CPUs from that of the sleep and the switch
  ([`benchmarks/kernel-latency/src/futex.rs:100`](src/futex.rs#L100 "exchange")).
- The NONOS call copies its message through the kernel, as the pipe case
  does; the futex case passes it through shared memory.
- A guest figure carries the VM exits of KVM on both sides; the host row
  shows their cost to Linux.
- A run with a guest needs `/dev/kvm`; the host run alone does not.
- The boot figure starts at kernel entry: UEFI and the NONOS loader come
  before it, and the Linux guest has no firmware stage, so a wall time
  from power on would not compare like with like.
- Each kernel reads its own clock; the Linux boot clock starts a little
  after entry, so its figure is the shorter by that gap.
- Memory footprint is the O-K6 figure of [`../os-boot`](../os-boot/README.md),
  not measured here again ([`docs/release/0.9.4/os.md:16`](../../docs/release/0.9.4/os.md#L16 "O-K6")).
- The NONOS figures of O-K3 to O-K5 come from the terminal `bench` table
  ([`docs/release/0.9.4/os.md:13`](../../docs/release/0.9.4/os.md#L13 "O-K3")),
  read from its screen; this run does not take them. The formally verified
  microkernel is a later unit.

## Check it yourself

```sh
cargo test --manifest-path benchmarks/kernel-latency/Cargo.toml
python3 -m unittest discover -s benchmarks/kernel-latency -p 'test_*.py'
python3 benchmarks/kernel-latency/run.py --reps 5
cat target/kernel-latency/summary.md
```
