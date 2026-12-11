# capsule_records

`records.probe` is the platform-records probe of
[docs/platform/records.md](../../docs/platform/records.md). Init starts it
once at boot on the `records` profile, right after the network stack
(`src/userspace/init/spawn_plan/network/spawn_records.rs`). It takes its
figures in order, prints one serial line for each, then `[RECORD] done`,
and exits. It serves nothing on its port. `tools/nonos-records` boots the
image and reads the lines.

## What it prints

`[RECORD] <name> <value> <unit> n=<count>`, with `p50=<v> p99=<v> max=<v>`
after a figure that has a spread, whose value is its p50. The count of a rate is
the bytes moved. A figure not taken is `[RECORD] <name> skipped <why>`.

| Figure | What is timed |
|---|---|
| `loopback_tcp_throughput` | 64 MiB from the probe to itself on 127.0.0.1 through `net.sockets`' in-service loopback, sent 32 KiB at a time and read back, in MiB/s |
| `loopback_tcp_rtt` | 10 000 one-byte round trips on that connection, in µs |
| `virtio_net_tcp_throughput` | 64 MiB to 10.0.2.2:5201, the sink `tools/nonos-records` runs on the QEMU host, up to the sink one-byte answer that it holds all of it, in MiB/s; skipped with `net.sockets`' status when the connect is refused five times, two seconds apart |
| `storage_seq_write` | a 256 MiB file streamed onto the data volume, 1 MiB per `MkDataFeed`, to its verified end, in MiB/s |
| `storage_seq_read` | the file read back in order, 4 MiB per `MkDataRead`, in MiB/s |
| `storage_rand_read_4k` | 2 000 reads of 4 KiB at random whole-block offsets of the file, in µs |
| `linux_start_true` | always skipped here; the host tool takes it, below |

Each time is the time-stamp counter read through the clock page
(`nonos_libc::time::counter_now`), at the rate the page gives
(`counter_hz`), never the milliseconds of the uptime clock. With no rate on the
page it prints `[RECORD] clock absent` and `done`, and exits 1.

The storage figures go through the data calls of the kernel, not vfs: vfs holds
every file in its own heap and refuses one past 64 MiB. On a live boot the
kernel holds the data volume in RAM and says so on the serial line
(`[DATA] ... volume is in memory`); `tools/nonos-records` writes
`data_volume_in_memory` beside the figures then. The file is removed after.

The probe does not take the start of a Linux program: `MkToolRun` starts
`tool.linux` only for a caller holding every right `capsule_linux` holds or
SpawnWindow (`src/userspace/tool_capsules/bound.rs`), and the probe holds
none. `tools/nonos-records --linux` types the Terminal `linux true` and
times it from the kernel `[LAUNCH]` exit lines (docs/platform/records.md).

## Authority

`CAPSULE_REQUIRED_CAPS := 0x40000005C`: Network (every sender to
`net.sockets`), IPC, Memory, FileSystem (`MkDataRead`) and StreamImport
(`MkDataFeedBegin`, `MkDataFeed`, `MkDataRemove`). Debug (`0x100`) is
optional, for its lines; only a kernel built with `capsule-serial-debug`
grants it, which the records profile keeps. The kernel mirror
(`src/userspace/capsule_records/spawn.rs`) requests the same bits and
`serial_debug_cap()`.

## Where it runs

`CAPSULE_DEV_ONLY := 1`, under the feature `nonos-capsule-records`, which
only the `records` profile names ([profiles](../../docs/build/profiles.md)).
Service `service:5238:records.probe`, reply
`reply:5239:endpoint.records.probe.reply`.

## Tests

`userland/records_proofs` mounts `src/stats.rs` (percentiles, rates, the
random offsets and every line) and tests it on the host;
`tools/nonos_records/test_parse.py` reads those lines as the tool does. The
rest runs only on a booted records image.
