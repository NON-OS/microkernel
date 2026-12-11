# Platform records

The figures a NONOS machine is held to: boot to the desktop, install, a Linux
program start, network throughput and latency, and storage. Each is
measured on a booted image with one command anyone can run, against a target,
and recorded here with the machine, the commit and the image it ran on.

## How a record is taken

- On a booted image under QEMU with KVM, never a host model of the code.
- On the standard image kernel and capsule set. A record that needs a probe
  inside the guest runs on the `records` profile, which is the standard image
  plus `capsule_records` and nothing else; the run writes both images'
  digests beside each figure, so no record comes from a tuned build.
- Times inside the guest come from the time-stamp counter, read through the
  clock page, not the milliseconds of the uptime clock. Each line gives the count
  and, where a figure has a spread, p50, p99 and the largest.
- Five boots, and the median of the five is the record.
- A target starts as a floor. Once a first run is measured, each target for
  loopback, virtio-net and storage is set to beat Linux on the same KVM guest,
  measured by the same tool, and that comparison is written here.

## Records

| Record | Command | Target | Last measured |
|---|---|---|---|
| Boot to desktop, kernel start to desktop | `tools/boot-time.sh --runs 5 --mem 4G --smp 4` | at most 3 s | not yet |
| Boot to desktop, launch to desktop (what a person waits) | the wall figure of the same run | at most 6 s | not yet |
| Install to a blank NVMe disk, write and read-back | `tools/nonos-records install` | at most 60 s | not yet |
| Linux program start, BusyBox `true`, p50 | `tools/nonos-records` | at most 15 ms | not yet |
| Loopback TCP throughput, 64 MiB | `tools/nonos-records` | at least 2 GiB/s | not yet |
| Loopback TCP round trip, 1 byte, p50 | `tools/nonos-records` | at most 30 µs | not yet |
| virtio-net TCP throughput to the host | `tools/nonos-records` | at least 1 GiB/s | not yet |
| Storage sequential write and read, 256 MiB, virtio-blk | `tools/nonos-records` | at least 500 MiB/s | not yet |
| Storage 4 KiB random read, p50 | `tools/nonos-records` | at most 200 µs | not yet |

## Where each figure comes from

**Boot.** The boot splash prints `[SPLASH] stepped aside at <ms>: the desktop
is up` off the uptime clock of the kernel; `tools/boot-time.sh` boots the sealed
image fresh N times per memory size and records that figure and the wall time
from `nix run .#qemu` to the line. A run whose splash says the dwell ran out,
or that prints no line before its timeout, is a failed run and is left out.

**Install.** The installer prints one line when a job ends:
`[INSTALL] done: wrote <bytes> B in <ms> ms, verified <bytes> B in <ms> ms`,
or `[INSTALL] failed after <ms> ms: <why>`, timed by the clock of the job
(`userland/capsule_install/src/install/job/finish.rs`). The line goes out
through MkDebug, so the image must grant the installer Debug, as a
development image does.

**The rest.** `capsule_records` and `tools/nonos-records` are not in the tree
yet. The probe prints `[RECORD] <name> <value> <unit> n=<count>` lines with
p50, p99 and the largest, and the tool boots the records image five times,
reads the lines and writes `target/records/records.json`.

## See also

- [Reproducible builds](../build/reproducible-builds.md)
- [IPC and syscall gate: record figures](../kernel/ipc-latency.md)
