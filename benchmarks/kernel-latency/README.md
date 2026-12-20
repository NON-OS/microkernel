# Kernel latency against Linux

The method and the Linux side of the system call and IPC part of the
CMP-KRN row of the 0.9.4 release table: the calls the booted NONOS
figures time, timed the same way on Linux on the same machine, under the
same virtualisation.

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
([`benchmarks/kernel-latency/src/lib.rs:47`](src/lib.rs#L47 "CASES")):

| Linux case | Beside the NONOS case | What one round is |
|---|---|---|
| syscall gate (getpid) | syscall gate (MkGetPid) | one raw getpid, no libc in front of it |
| futex call and reply | ipc call and reply | the client hands a message over and sleeps on a futex, the server wakes, echoes it and sleeps |
| pipe call and reply | ipc call and reply | 8 bytes written down one pipe and echoed back up another |

The futex case is the fair one against the endpoint call: each side sleeps
in the kernel until the other wakes it, as a NONOS server waits in KRCV
([`benchmarks/kernel-latency/src/futex.rs:58`](src/futex.rs#L58 "serve")).
The pipe case is the figure other Linux comparisons publish, kept so this
one can be read against them.

Both sides time each round alone with the same code. The clock is the
NONOS file itself, mounted by path
([`benchmarks/kernel-latency/src/lib.rs:24`](src/lib.rs#L24 "clock.rs")): the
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
  ([`benchmarks/kernel-latency/initramfs.py:34`](initramfs.py#L34 "build"));
- NONOS in a KVM guest, through `latency.sh`.

The two guests share the QEMU of the flake (`pkgs.qemu`), its accelerator
and CPU model
([`tools/nonos_qemu/machine.py:26`](../../tools/nonos_qemu/machine.py#L26 "accel")),
q35, 4 GB and 4 CPUs
([`benchmarks/kernel-latency/run.py:77`](run.py#L77 "linux_runs")). The
Linux kernel is `pkgs.linuxPackages.kernel` of the nixpkgs the flake
locks, the kernel the llama.cpp guest boots
([`tools/nix/llama-guest.nix:22`](../../tools/nix/llama-guest.nix#L22 "kernel")).

The table takes, per system and case, the median of the p50 of each boot
and of the p90 of each boot, with the range of each, and counts a boot
that failed a case or lost it
([`benchmarks/kernel-latency/src/summary.rs:60`](src/summary.rs#L60 "table")).
`summary.md` heads it with the commit, the date, the CPU model, the host
kernel, the guest kernel, the QEMU version and the NONOS image sha256.

## Limits

- The program is x86_64 only. Nil is x86_64, and a register convention
  never run is a guess.
- Neither side pins its threads. Whether the two threads of a call share a
  CPU is left to each scheduler, which is part of what each kernel costs.
- The NONOS call copies its message through the kernel; the futex case
  passes it through shared memory and the kernel only sleeps and wakes.
  The pipe case copies, as NONOS does.
- A guest figure carries the VM exits of KVM on both sides alike. The host
  row shows what they cost Linux.
- Figures from a run without `/dev/kvm` are not kept: `run.py` stops.
- The formally verified microkernel of the row, boot time and memory
  footprint are later units.

## Check it yourself

```sh
cargo test --manifest-path benchmarks/kernel-latency/Cargo.toml
python3 benchmarks/kernel-latency/run.py --reps 5
cat target/kernel-latency/summary.md
```
