# capsule_linux: capabilities, interface and boxed runs

The capabilities the personality holds, the service it answers, and how a run is held to a named box; part of [capsule_linux](../README.md).

## Capabilities

From `Capsule.mk`:

```make
# = CoreExec 0x1 | IPC 0x8 | Memory 0x10 | Crypto 0x20 | FileSystem 0x40
#   | Debug 0x100 | GfxQuery 0x800 | GfxCreate 0x1000 | StoreWrite 0x4000000
#   | ForeignExec 0x100000000 = 0x104001979
CAPSULE_REQUIRED_CAPS    := 0x104001979
CAPSULE_OPTIONAL_CAPS    := 0x610000004
```

The comment says no other capsule holds ForeignExec, and that Network (0x4), LocalSign
(0x200000000), StreamImport (0x400000000) and Keyring (0x10000000) are optional. The install role
asks for the first three, StreamImport so it may start the model fetcher within its own
capabilities. The keep role asks for StreamImport, to feed a kept home to the data volume. The run
role asks for Keyring, to have the key of a kept home: the keyring answers that role its two home
operations and nothing else. So no run of a guest holds Network, the right to vouch or the right
to feed the data volume. Extra instance endpoints for the install, run and terminal roles are listed in
`CAPSULE_INSTANCE_ENDPOINTS`.

## Interface

Service `service:4936:app.linux`, reply `reply:4937:endpoint.app.linux.reply`, plus the
instance endpoints above. Arguments: `install <name> <hash>` or `run <name> [cli]`
([`src/linux/run_mode.rs`](../src/linux/run_mode.rs)).

The exit code of the installer is its reason (`install/why.rs`), which the store shows in words.

## Boxed runs

The terminal `linux --box <box> <program> [args]` runs the program held to a named box
([`src/linux/boxed/`](../src/linux/boxed), armed in `terminal_box.rs`):

- `strict`: no network; only the `/tmp` of the run is written.
- `offline`: no network; the image is read-only, and the folders of the run (`/tmp`, `/home`,
  `/root`, `/run`, `/var/tmp`, `/dev/shm`) are written.
- `allow:<folder>,...`: only the folders named, each inside those, are written. A destination
  item (`net:<IPv4 or name>:<port>`) lets the run open TCP streams to it, over the anonymity
  network, and to nothing else. Such a box runs in the same terminal role as any other; the
  anonymity front grants its family the network on the box the kernel kept in the run argv
  ([`src/linux/net/grant`](../src/linux/net/grant), [`design/network-grant.md`](../design/network-grant.md)); the report names each destination reached
  (`boxed/connected.rs`, `boxed/net_report.rs`).

Each box grants a terminal and execve; every program the run execs is held to it too. The box
narrows the policy of the program (`app/identity_box.rs`) and never widens it, but for one case:
a program with no policy of its own (the default of the project) gets NET_ANON from a box naming
destinations, held to exactly that list, and so does each such program the run execs. A
program whose published policy grants no network has none in any box. Each box has one hash,
BLAKE3 under `NONOS.linux.box.v1` of its canonical form (`boxed/hash.rs`).

At the end the run sends a `BOX REPORT v1` to the terminal that started it: the box and its hash,
what the program actually had (the box narrowed by its own policy), each kind of refused action
with its count and first three examples, whether it started, and the exit status, followed by one
`[BOX] v=1 preset=... policy=... refused=N <kind>=N ... started=yes|no exit=N source=capsule_linux`
line. The terminal names the run a key ahead of its words (`--box-key=<hex>`), and every report
frame opens with `TAG_BOX` and that key (`boxed/frames.rs`), so the guest, which writes the same
channel and never sees the key, cannot forge the report; the terminal draws it after the run
output ends and writes the `[BOX]` line to the serial log. A full inbox is waited on, not dropped.
A run that stops before its guest starts still reports why (`start_stop.rs`). A refused action is
counted once for each kind per call. The counts are the enforcement of this capsule, not the kernel
sealed histogram, which counts by errno.

The app_id of the program is noted to slot 0 of the seal of the kernel before its guest starts
(`seal_note.rs`, I-C6), so a family running a proved program is kept to be proved; the
the BusyBox of capsule, whose app_id no verifier takes, is not noted.
