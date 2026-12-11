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

**The rest.** `capsule_records` (`userland/capsule_records`) is the probe:
init starts it once at boot on the `records` profile, after the network
stack, and it prints `[RECORD] <name> <value> <unit> n=<count>`, with
`p50=<v> p99=<v> max=<v>` where a figure has a spread (whose value is its
p50), `[RECORD] <name> skipped <why>` for a figure it did not take, and
`[RECORD] done` last. Its times are the time-stamp counter through the clock
page. `tools/nonos-records` boots the records image five times, reads the
lines and writes `target/records/records.json`.

- Loopback: one TCP connection from the probe to itself on 127.0.0.1,
  which `net.sockets` pairs inside the service; 64 MiB through it, then
  10 000 one-byte round trips on it.
- virtio-net: 64 MiB to 10.0.2.2:5201, QEMU user-network address for the
  host, where the tool runs a sink that answers once it holds all of it.
  `net.sockets` refuses a connect to a private address while the chosen
  network is not Direct, and the line then says skipped with its status.
- Storage: a 256 MiB file streamed onto the data volume and read back
  through the data calls of the kernel (`MkDataFeed`, `MkDataRead`), then 2 000
  random 4 KiB reads, then removed. vfs is not the path: it keeps every file
  in its own heap and refuses one past 64 MiB. On a live boot the kernel
  holds the volume in RAM and says so (`[DATA] ... volume is in memory`),
  and `records.json` then says `data_volume_in_memory`: those storage
  figures measure no disk and are not virtio-blk records.
- Linux program start: not taken by the probe. `MkToolRun` starts
  `tool.linux` only for a caller holding every right `capsule_linux` holds
  (ForeignExec, StoreWrite, the graphics rights) or SpawnWindow, and the
  probe needs none for its own calls, so the line says skipped.

## How to run them

On a machine with KVM, from a checkout at the commit to record:

```
make dev-image PROFILE=standard
make dev-image PROFILE=records
tools/nonos-records --runs 5
```

`capsule_records` is a development capsule, so both images are development
twins (`standard-dev`, `records-dev`), whose kernel features differ only by
`nonos-capsule-records`. The tool boots
`target/dev/tree/target/release/records-dev/nonos.img` with
`nix run .#qemu -- --fresh --headless --smp 4 --mem 4G` and the network on,
reads each boot lines up to `[RECORD] done`, and writes each record
median over the runs (of the value, p50, p99 and the largest), every run
lines, the sha256 of the records image and of
`target/dev/tree/target/release/standard-dev/nonos.img`, the commit, the
host CPU model and the accelerator. Without KVM it runs under TCG and
`records.json` says the figures are not records. `--image`, `--standard`,
`--runs` and `--out` name others.

`tools/nonos-records install` prints what a person runs for the install
figure today: no tool drives the installer screens yet.

## See also

- [Reproducible builds](../build/reproducible-builds.md)
- [IPC and syscall gate: record figures](../kernel/ipc-latency.md)
