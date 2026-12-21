# capsule_records

`records.probe` is the platform-records probe of
[docs/platform/records.md](../../docs/platform/records.md). Init starts it
once at boot right after the network stack, under the feature `nonos-capsule-records`
([`spawn.rs:41`](../../src/userspace/init/spawn_plan/network/spawn.rs#L41 "spawn_records"),
[`spawn_records.rs:21-22`](../../src/userspace/init/spawn_plan/network/spawn_records.rs#L21-L22 "nonos")).
It takes its figures in order, prints one serial line for each, then `[RECORD] done`, and exits
([`run.rs:33-55`](src/run.rs#L33-L55 "run")). It serves nothing on its port.
`tools/nonos-records` boots the image and reads the lines
([`parse.py`](../../tools/nonos_records/parse.py#L38 "IN_MEMORY")).

## What it prints

`[RECORD] <name> <value> <unit> n=<count>`, with `p50=<v> p99=<v> max=<v>`
after a figure that has a spread, whose value is its p50. The count of a rate is
the bytes moved. A figure not taken is `[RECORD] <name> skipped <why>`
([`stats.rs:97-110`](src/stats.rs#L97-L110 "rate_line")).

| Figure | What is timed |
|---|---|
| `loopback_tcp_throughput` | 64 MiB from the probe to itself on the loopback address through `net.sockets`, sent 32 KiB at a time and read back, in MiB/s ([`loopback.rs:31-38`](src/loopback.rs#L31-L38 "LOCAL")) |
| `loopback_tcp_rtt` | 10 000 one-byte round trips on that connection, in µs ([`loopback.rs:39`](src/loopback.rs#L39 "TRIPS")) |
| `virtio_net_tcp_throughput` | 64 MiB to port 5201 of the sink `tools/nonos-records` runs on the QEMU host, up to the one-byte answer of the sink that it holds all of it, in MiB/s; skipped with the status of `net.sockets` when the connect is refused five times, two seconds apart ([`virtio.rs:33-38`](src/virtio.rs#L33-L38 "HOST"), [`virtio.rs:73-84`](src/virtio.rs#L73-L84 "connected")) |
| `storage_seq_write` | a 256 MiB file streamed onto the data volume, 1 MiB per `MkDataFeed`, to its verified end, in MiB/s ([`disk.rs:35-37`](src/disk.rs#L35-L37 "FILE")) |
| `storage_seq_read` | the file read back in order, 4 MiB per `MkDataRead`, in MiB/s ([`disk.rs:38`](src/disk.rs#L38 "READ")) |
| `storage_rand_read_4k` | 2 000 reads of 4 KiB at random whole-block offsets of the file, in µs ([`disk.rs:39-40`](src/disk.rs#L39-L40 "BLOCK")) |
| `linux_start_true` | always skipped here; the host tool takes it, below ([`run.rs:52`](src/run.rs#L52 "linux_start_true")) |

Each time is the time-stamp counter read through the clock page
(`nonos_libc::time::counter_now`), at the rate the page gives (`counter_hz`), never the
milliseconds of the uptime clock ([`io.rs:37-45`](src/io.rs#L37-L45 "new")). With no rate on the
page it prints `[RECORD] clock absent` and `done`, and exits 1
([`run.rs:34-38`](src/run.rs#L34-L38 "clock")).

The storage figures go through the data calls of the kernel, not vfs
([`disk.rs:28-29`](src/disk.rs#L28-L29 "mk_data_feed")): vfs holds every file in its own heap.
On a live boot the kernel holds the data volume in RAM and says so on the serial line
(`[DATA] ... volume is in memory`); `tools/nonos-records` writes `data_volume_in_memory` beside
the figures then ([`report.py:42`](../../tools/nonos_records/report.py#L42 "data_volume_in_memory")).
The file is removed after ([`disk.rs:69`](src/disk.rs#L69 "mk_data_remove")).

The probe does not take the start of a Linux program: a tool never holds more than the process
that runs it unless that process holds SpawnWindow
([`bound.rs:6`](../../src/userspace/tool_capsules/bound.rs#L6 "SpawnWindow")), and the probe holds
neither ([`run.rs:30`](src/run.rs#L30 "LINUX_WHY")). `tools/nonos-records --linux` types the
Terminal `linux true` and times it from the kernel `[LAUNCH]` exit lines
([`drive.py:19-21`](../../tools/nonos_records/drive.py#L19-L21 "linux")).

## Authority

`CAPSULE_REQUIRED_CAPS := 0x40000005C` ([Capsule.mk](Capsule.mk#L25 "CAPSULE_REQUIRED_CAPS")):
Network (every sender to `net.sockets`), IPC, Memory, FileSystem (`MkDataRead`) and StreamImport
(`MkDataFeedBegin`, `MkDataFeed`, `MkDataRemove`)
([`caps.toml:8-42`](../../abi/caps.toml#L8-L42 "NETWORK")). Debug (`0x100`) is optional, for its
lines ([Capsule.mk](Capsule.mk#L26 "CAPSULE_OPTIONAL_CAPS")); only a kernel built with
`capsule-serial-debug` grants it. The kernel mirror requests the same bits and
`serial_debug_cap()` ([`spawn.rs:39-45`](../../src/userspace/capsule_records/spawn.rs#L39-L45 "requested_caps")).

## Where it runs

`CAPSULE_DEV_ONLY := 1` ([Capsule.mk](Capsule.mk#L29 "CAPSULE_DEV_ONLY")), under the feature
`nonos-capsule-records`, which the `records` profile names
([`config.nix:208`](../../tools/nix/config.nix#L208 "kernel"),
[profiles](../../docs/build/profiles.md)). Service `service:5238:records.probe`, reply
`reply:5239:endpoint.records.probe.reply` ([Capsule.mk](Capsule.mk#L17-L18 "CAPSULE_SERVICE_ENDPOINT")).

## Tests

`userland/records_proofs` mounts `src/stats.rs` (percentiles, rates, the random offsets and every
line) and tests it on the host ([`lib.rs:22`](../records_proofs/src/lib.rs#L22 "path"));
`tools/nonos_records/test_parse.py` reads those lines as the tool does
([`test_parse.py`](../../tools/nonos_records/test_parse.py#L26 "DATA")). The rest runs only on a
booted records image.
