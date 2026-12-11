# capsule_lab_probe

`lab.probe` is a lab build check of `net.raw`. At boot it opens one raw
socket through `net.raw`, sends a TCP SYN to ports 9000, 9001, 9002, 9003 and
22 on the host of the lab, reads back what the lab card hears for 3 s, prints the
result on the serial line and exits. It serves nothing on its port.

The host of the lab is the first lab network address plus 2, where QEMU user
network puts its host. The lab (the address of the lab card and its networks)
comes as the two spawn arguments of the probe, the same ones `net.raw` gets
(`src/userspace/capsule_lab_probe/lab_args.rs`); the probe reads them with
`net.raw` parser (`#[path]` to `capsule_net_raw/src/lab/mod.rs`).

## What it reports

Each line starts with `[LAB-PROBE]`:

- `<host> open [..] closed [..]`: ports that answered SYN-ACK and ports that
  answered RST to the source port of the probe, 40000.
- `captured N frames, M with an end outside the lab`: every frame read back,
  and how many IPv4 frames had a source or destination outside every lab
  network.
- `done: the lab segment only` when M is 0, otherwise
  `done: FRAMES FROM OUTSIDE THE LAB`.

It exits 0 after the report. It exits 1, after one line saying why, when its
arguments are not a lab, when `net.raw` does not register within about 30 s,
or when `OP_OPEN` is refused (with the status). A SYN that is still not sent
after 30 tries is named with its status, and the run goes on.

## Authority

`CAPSULE_REQUIRED_CAPS := 0xC00000000019`: CoreExec (for `MkArgs`), IPC,
Memory, RawNetInject and RawNetCapture, both raw bits for its one socket.
`CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, for its serial lines. A kernel built
without `nonos-lab-raw-net` withholds both raw bits from every capsule, and
`net.raw` checks them again on each request. The kernel mirror
(`src/userspace/capsule_lab_probe/spawn.rs`) requests CoreExec, IPC, Memory,
`serial_debug_cap()`, RawNetInject and RawNetCapture.

Its calls are `MkArgs`, `MkServiceLookup`, `MkIpcCall` (to `net.raw`),
`MkIpcRecvFrom` on its own port 4454 (only as a timed wait), `MkTimeMillis`,
`MkDebug` and `MkExit`. `userland/net_raw_proofs` (`src/manifest`) holds those
calls against its manifest.

## Where it runs

`CAPSULE_DEV_ONLY := 1`. The feature `nonos-capsule-lab-probe` requires
`nonos-capsule-net-raw`, which requires `nonos-lab-raw-net`; the `lab` profile
is the only one that turns them on (`docs/build/profiles.md`). Init spawns it
after `net.raw` (`src/userspace/init/spawn_plan/network/spawn_raw.rs`). Service
`service:4454:lab.probe`, reply `reply:4455:endpoint.lab.probe.reply`.

## Tests

`userland/net_raw_proofs` mounts `src/scan/mod.rs` (the SYN it builds and how a
captured frame is read: open, closed, outside the lab, or other) and tests it
on the host, including that each SYN passes `net.raw` admission. The rest of
the probe runs only in a booted lab image. It checks only what the lab card
heard while it listened; it does not show that nothing else left the machine.
