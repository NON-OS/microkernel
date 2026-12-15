# Platform records

The figures a NONOS machine is held to: boot to the desktop, install, a Linux
program start, network throughput and latency, and storage. Each is
measured on a booted image with one command anyone can run, against a target,
and recorded here with the machine, the commit and the image it ran on.

## How a record is taken

- On a booted image under QEMU with KVM, never a host model of the code.
- On the standard image kernel and capsule set. A record that needs a probe
  inside the guest runs on the `records` profile: the standard image plus
  `capsule_records` and the kernel launch trace (`nonos-launch-trace`),
  nothing else. The run writes both images' digests beside each figure, so
  no record comes from a tuned build.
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
| Install to a blank NVMe disk, write and read-back | `tools/nonos-records --installed --reinstall` | at most 60 s | not yet |
| Linux program start, `linux true` in the Terminal, p50 | `tools/nonos-records` | at most 15 ms | not yet |
| Loopback TCP throughput, 64 MiB | `tools/nonos-records` | at least 2 GiB/s | not yet |
| Loopback TCP round trip, 1 byte, p50 | `tools/nonos-records` | at most 30 µs | not yet |
| virtio-net TCP throughput to the host | `tools/nonos-records` | at least 1 GiB/s | not yet |
| Storage sequential write and read, 256 MiB, virtio-blk, installed disk | `tools/nonos-records --installed` | at least 500 MiB/s | not yet |
| Storage 4 KiB random read, p50, virtio-blk, installed disk | `tools/nonos-records --installed` | at most 200 µs | not yet |
| Storage on the RAM volume of a live boot, the same three figures | `tools/nonos-records` | none: RAM, not a disk | not yet |

## Where each figure comes from

**Boot.** The boot splash prints `[SPLASH] stepped aside at <ms>: the desktop
is up` off the uptime clock of the kernel; `tools/boot-time.sh` boots the sealed
image fresh N times per memory size and records that figure and the wall time
from `nix run .#qemu` to the line. A run whose splash says the dwell ran out,
or that prints no line before its timeout, is a failed run and is left out.

**Install.** The installer prints `[INSTALL] done: wrote <bytes> B in <ms>
ms, verified <bytes> B in <ms> ms` or `[INSTALL] failed after <ms> ms: <why>`
by the clock of its job, through MkDebug, which a development image grants.
`--installed --reinstall` walks setup with Install chosen, then the
screens of the installer to Confirm (the word `rget`, from the serial of the target
`NONOS-TARGET`), by keys over the QEMU monitor, and keeps the line in
`records.json` under `installed.install`.

**Linux program start.** Taken as a person starts one: the Terminal command `linux
true`, typed and entered. The Terminal calls `MkToolRun` for `tool.linux`,
which spawns the Linux personality as `app.linux.term`, and it runs the
BusyBox 1.36.1 embedded in `capsule_linux`. An nsh session does not reach
that path: the shell of nsh.front is the shared `nonos_shell`, which has no
`linux` command, and the Terminal takes a command only from its keyboard and
from the tool tiles of the Launchpad, which no image builds ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")). So `--linux N` (20 by default)
walks first-boot setup by keys to a Terminal once the probe is done, then
types `linux true` N times, each once the last has ended. The probe gets no
new right; its skip line stays, and the kernel line stands in for it.
Under `nonos-launch-trace` the kernel writes one line, in one write, for each
launch that ends before its first frame:

```
[LAUNCH] app.linux.term pid=41 cert=400 ... frame=- total=1000 end=exit status=0 spawn_ns=5000000 exit_ns=9250000
```

`status` is the exit code of the process itself (`-` for a kill or a fault), and
`spawn_ns` and `exit_ns` are the counter clock at the spawn call and at the
exit, in nanoseconds (`launch_trace/exit.rs`). The figure is `exit_ns -
spawn_ns` over the status-0 runs of the boot: p50, p99 and the largest per boot,
then the median over the boots.

**The rest.** `capsule_records`, the probe, runs once at boot after the
network stack and prints `[RECORD] <name> <value> <unit> n=<count>`, with
`p50=<v> p99=<v> max=<v>` where a figure has a spread (its value is the p50),
`[RECORD] <name> skipped <why>` for a figure not taken, and `[RECORD] done`.

- Loopback: one TCP connection from the probe to itself on 127.0.0.1,
  which `net.sockets` pairs inside the service; 64 MiB through it, then
  10 000 one-byte round trips on it.
- virtio-net: 64 MiB to 10.0.2.2:5201, the QEMU user-network address for the
  host, where the tool runs a sink that answers once it holds all of it.
  `net.sockets` refuses a connect to a private address while the chosen
  network is not Direct, and the line then says skipped with its status.
- Storage: a 256 MiB file streamed onto the data volume and read back
  through `MkDataFeed` and `MkDataRead`, then 2 000 random 4 KiB reads, then
  removed. A live boot holds the volume in RAM (`[DATA] ... volume is in
  memory`), so its figures go in `records.json` with `"storage": "ram"`.
  `--installed` boots the installed disk alone on virtio-blk (the
  `target=virtio-blk` lane), and its figures go under `installed` with
  `"storage": "virtio-blk"` and the disk sha256, taken before its boots;
  one that keeps nothing yet holds its volume in RAM and says `ram` too.

## How to run them

On a machine with KVM and 25 GB free, at the commit to record:

```
make dev-image PROFILE=standard
make dev-image PROFILE=records
tools/nonos-records --runs 5 --linux 20 --installed --reinstall
```

Every boot is `nix run .#qemu -- --headless --smp 4 --mem 4G`, network on.
Live runs add `--fresh --image <records-dev/nonos.img>`; the install boot adds
`--tpm --install-target` to those; installed runs are `--tpm --installed
--lane target=virtio-blk`, never `--fresh`: a new TPM cannot open the volume
the install sealed. Without `--reinstall` a run boots the same disk again.
`target/records/records.json` holds the commit, the host CPU, the
accelerator, every sha256, the QEMU flags of each kind, the lines of every run and
the median of each record; under TCG it says the figures are not records.

No figure here is measured yet: the Linux start and the installed disk were
checked on the host only, where no disk room was left to build the images.

## See also

- [Reproducible builds](../build/reproducible-builds.md)
- [IPC and syscall gate: record figures](../kernel/ipc-latency.md)
