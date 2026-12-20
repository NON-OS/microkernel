# capsule_model_fetch: spawn, the microkernel contract and authority

This page covers how the Terminal spawns the tool, the system calls it makes, and the authority it holds.

## How it is spawned

The Terminal checks the tier words and calls `MkToolRun("tool.model-fetch",
argv)`, argv being `get` or `tiers` and the tiers, NUL-separated. The kernel
(`src/userspace/tool_capsules/model_fetch`) spawns it through the verified path,
its signed artifacts baked in with feature `nonos-capsule-model-fetch`, parented
to the Terminal, which shows its lines and stops it on Ctrl-C. Refusals: ENOENT
not built in, ENETDOWN no network this boot, EPERM caller lacks Network or file
access or artifacts fail to verify, EBUSY a fetcher already holds its endpoint
(`service:4960`), EACCES Linux and Qwen off.

The Linux installer (`app.linux.install`, which holds Network and FileSystem
as the Terminal does) starts it the same way with `get TIER` when a Qwen tier
installed from the store lacks a model file (`install/fetcher.rs` in
`capsule_linux`). It drains the output and drops it, so nothing the fetcher
says reaches the serial log through it, and reads the reason in the exit
status.

Exit ([`src/exit.rs`](../src/exit.rs), included by the installer by `#[path]`): 0 done, 1 a file
refused otherwise (no mirror served it), 2 usage or unknown tier, 3 no signed
catalogue, 4 the chosen network is not running, 5 no data volume, no NONOS disk
at all (ENODEV), 6 volume locked (EACCES), 7 bytes not the pin or the name taken
(EBADMSG, EEXIST), 8 no room (ENOSPC; on a live session, whose volume is in
memory, that memory filling), 9 another download holds the volume stream
(EBUSY), 10 a file name too long for the volume to keep, 11 the tier needs more
memory than the machine has in all, 12 the volume could not be reached (EIO,
EAGAIN), which a retry may get past, 13 too little free memory to hold a live
the volume of the session at all (ENOMEM). With several tiers, the first refusal.

## Microkernel contract

- `MkDataFeedBegin(name, sha256, bytes, probe)`: returns the byte to feed
  from; EALREADY when `<name>.sha256` records that digest; ENOSPC when the rest
  will not fit; EBUSY while another live process holds the one stream allowed.
  `probe=1` (`qwen tiers`) reports where a stream stands and holds nothing.
- `MkDataFeed(buf, len, 0)`: at most 1 MiB a call, sealed and hashed; EFBIG
  past the declared length. A mark `<name>.partial` is saved every 64 MiB.
- `MkDataFeed(0, 0, 1)` finishes: EINPROGRESS when bytes are missing; EBADMSG,
  stream and mark discarded, when the SHA-256 of what was sealed is not the
  digest named at begin. Else the kernel links the file, reads it back and
  hashes it again (EBADMSG and unlink on a mismatch), then writes the
  `<name>.sha256` record. `MkDataFeed(0, 0, 2)` puts it down, mark saved.

The kernel holds the file to the digest named at begin; the capsule names only
pinned digests. It also uses `MkArgs`, `MkServiceLookup`, `MkIpcCall`,
`MkPrivateWrite`, `MkProcStat` (machine memory), the crypto calls and `MkExit`.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x40000003D`, also declared in [`src/caps.rs`](../src/caps.rs) (checked
by `scripts/check_declared_caps.py` before signing) and the kernel `spawn.rs`.

| Bit | Capability | Used for |
|---|---|---|
| `0x001` | CoreExec | run at all |
| `0x004` | Network | reach the services that carry a connection (`net.sockets` admits only Network holders) |
| `0x008` | IPC | `MkIpcCall` to `net.socks5`, `net.anon`, `net.sockets`, `crypto_pool`; `MkPrivateWrite` |
| `0x010` | Memory | the heap holding TLS records and the 1 MiB feed batch |
| `0x020` | Crypto | `CryptoRandom` and X25519 for the TLS handshake |
| `0x400000000` | StreamImport | `MkDataFeedBegin` and `MkDataFeed` |

No FileSystem (`0x040`): `MkDataRead` and `MkDataStat` need it and StreamImport
grants no read, so a process that holds sockets cannot read what the volume
holds. No Debug (`0x100`): its only output is its own inbox, read by the
Terminal that started it, so tier names, mirror hosts and progress do not reach
the serial log through it. A line the inbox cannot take within 5 s is dropped.
