# capsule_ramfs

## Role

`capsule_ramfs` is the volatile in-memory file capsule. It provides a small
file namespace without putting filesystem policy back into the kernel and
without touching persistent storage. Each file is sealed in memory under its
own key. The page is [Storage](../../docs/drivers/storage/README.md).

```text
client --(8-byte "seq | op" request over MkIpc)--> ramfs -- sealed files in memory
ramfs --(seq | status | data)--> kernel reply endpoint 0x1_0000_0001
```

The kernel starts it first among the core services, as `RAMFS`, before
keyring, entropy, crypto and policy
([`src/userspace/init/entry.rs:32-33`](../../src/userspace/init/entry.rs#L32-L33 "spawn_ramfs"), [`src/userspace/init/spawn_plan/core.rs:20-23`](../../src/userspace/init/spawn_plan/core.rs#L20-L23 "spawn_ramfs")). The kernel side
holds only the spawner, embed and state; no kernel module sends it file
requests and no `/ram` path route exists in the kernel
([`src/fs/ramfs_capsule/mod.rs:20-25`](../../src/fs/ramfs_capsule/mod.rs#L20-L25 "spawn_ramfs_capsule")).

## Endpoint and capabilities

| Item | Value |
|---|---|
| Service endpoint | `service:4096:ramfs` ([`userland/capsule_ramfs/Capsule.mk:14`](Capsule.mk#L14 "CAPSULE_SERVICE_ENDPOINT")) |
| Reply endpoint | `reply:4097:endpoint.4294967297` ([`userland/capsule_ramfs/Capsule.mk:15`](Capsule.mk#L15 "CAPSULE_REPLY_ENDPOINT")) |
| Capabilities | `0x38`: IPC, Memory and Crypto ([`userland/capsule_ramfs/Capsule.mk:17`](Capsule.mk#L17 "CAPSULE_REQUIRED_CAPS"), [`src/fs/ramfs_capsule/spawn.rs:56`](../../src/fs/ramfs_capsule/spawn.rs#L56 "requested_caps")) |
| IPC peers | `app.browser`, `app.terminal`, `net.dns`, `net.sockets`, `power`, `tool.tokei`, `vfs_pool` ([`userland/capsule_ramfs/Capsule.mk:20`](Capsule.mk#L20 "CAPSULE_IPC_PEERS")) |

## Wire

A request is `seq` (u32), `op` (u16) and 2 reserved bytes that must be zero,
all little-endian, then the payload
([`userland/capsule_ramfs/src/protocol/decode.rs:19-30`](src/protocol/decode.rs#L19-L30 "decode_request")). A reply is `seq`, a signed 32-bit
status and the data ([`userland/capsule_ramfs/src/protocol/encode.rs:21-27`](src/protocol/encode.rs#L21-L27 "encode_response")). A message is at most 8192
bytes ([`userland/capsule_ramfs/src/server/runner.rs:27`](src/server/runner.rs#L27 "MAX_MSG")). A request that fails decode is answered with
`EINVAL` under sequence 0, and every reply is sent to the kernel reply endpoint
`0x1_0000_0001` ([`userland/capsule_ramfs/src/server/runner.rs:41-50`](src/server/runner.rs#L41-L50 "KERNEL_REPLY_ENDPOINT"), [`userland/capsule_ramfs/src/protocol/types.rs:26`](src/protocol/types.rs#L26 "KERNEL_REPLY_ENDPOINT")).

| Op | Payload | Success status | Errors |
|---|---|---|---|
| 1 open | flags u32 (`0x1` create, `0x2` truncate), path length u16, UTF-8 path ([`userland/capsule_ramfs/src/protocol/types.rs:17-24`](src/protocol/types.rs#L17-L24 "OPEN_FLAG_CREATE")) | 0, with the 8-byte handle | `ENOENT`, `ENOSPC`, `EIO`, `EMFILE`, `EINVAL` ([`userland/capsule_ramfs/src/server/handlers/open.rs:27-68`](src/server/handlers/open.rs#L27-L68 "open")) |
| 2 close | handle u64 | 0 | `EACCES`, `ENOENT` ([`userland/capsule_ramfs/src/server/handlers/close.rs:22-35`](src/server/handlers/close.rs#L22-L35 "close")) |
| 3 read | handle u64, offset u64, count u32 | bytes returned, with the bytes | `EACCES`, `ENOENT`, `EIO` ([`userland/capsule_ramfs/src/server/handlers/read.rs:25-53`](src/server/handlers/read.rs#L25-L53 "read")) |
| 4 write | handle u64, offset u64, data | bytes written | `EACCES`, `ENOENT`, `EIO`, `EFBIG`, `ENOSPC` ([`userland/capsule_ramfs/src/server/handlers/write.rs:26-56`](src/server/handlers/write.rs#L26-L56 "write")) |
| 5 truncate | handle u64, length u64 | 0 | as write ([`userland/capsule_ramfs/src/server/handlers/truncate.rs:26-55`](src/server/handlers/truncate.rs#L26-L55 "truncate")) |

Any other op is `EINVAL` ([`userland/capsule_ramfs/src/server/dispatch.rs:38`](src/server/dispatch.rs#L38 "EINVAL")). The status values are negative
POSIX numbers ([`userland/capsule_ramfs/src/protocol/errno.rs:17-23`](src/protocol/errno.rs#L17-L23 "ENOENT")). With the 8-byte header and 16 bytes of
handle and offset, one write carries at most 8168 bytes of data.

## Handles

A handle names a path and the process that opened it. The table holds 1024
handles and one owner at most 512 of them
([`userland/capsule_ramfs/src/handles.rs:20-23`](src/handles.rs#L20-L23 "PER_OWNER")). Only the owner may use or close a handle;
the kernel (pid 0) may use any
([`userland/capsule_ramfs/src/handles.rs:53-70`](src/handles.rs#L53-L70 "path_for")). Every 2000 ms, or at once when the table is full,
handles of processes that have ended are closed; kernel handles are kept
([`userland/capsule_ramfs/src/server/reap.rs:25-52`](src/server/reap.rs#L25-L52 "REAP_GAP_MS"), [`userland/capsule_ramfs/src/handles.rs:88-92`](src/handles.rs#L88-L92 "close_ended")).

## Store and sealing

Files live in a map from path to key, nonce and ciphertext
([`userland/capsule_ramfs/src/store/types.rs:23-31`](src/store/types.rs#L23-L31 "File")). Limits: 2 MiB per file, 8 MiB of plaintext in all,
1024 files ([`userland/capsule_ramfs/src/store/limits.rs:30-38`](src/store/limits.rs#L30-L38 "MAX_FILE_BYTES")). A file gets a random 32-byte key when it is
created ([`userland/capsule_ramfs/src/store/state.rs:34-45`](src/store/state.rs#L34-L45 "ensure")). Every write or truncate opens the whole file,
changes it, draws a fresh 12-byte nonce and seals it again with
ChaCha20-Poly1305 and a 16-byte tag
([`userland/capsule_ramfs/src/store/write.rs:25-62`](src/store/write.rs#L25-L62 "write_at"), [`userland/capsule_ramfs/src/store/crypto/constants.rs:16-19`](src/store/crypto/constants.rs#L16-L19 "ALGO_CHACHA20_POLY1305")). Size and space are
checked before anything is opened, so a refused write changes nothing
([`userland/capsule_ramfs/src/store/write.rs:35-39`](src/store/write.rs#L35-L39 "MAX_FILE_BYTES")). A read opens the file and returns the slice asked
for, empty past the end ([`userland/capsule_ramfs/src/store/read.rs:24-40`](src/store/read.rs#L24-L40 "read_at")). A failed random draw or AEAD call is
`EIO`. Nothing survives a restart of the capsule.

## Images

The feature `nonos-capsule-ramfs` is in `microkernel-capsules`,
`microkernel-ramfs`, `microkernel-desktop-offline` and every desktop built on
it, `microkernel-terminal-only`, `microkernel-terminal-smoketest` and the two
input end-to-end images ([`Cargo.toml:534-539`](../../Cargo.toml#L534-L539 "microkernel-capsules"), [`Cargo.toml:1175`](../../Cargo.toml#L1175 "nonos-capsule-ramfs")).

## Explicit non-goals today

No disk backing, journaling, fsck, permissions database, encryption-at-rest,
mount stack, block driver, or persistent namespace is implemented here.

## Tests

`fs_proofs` builds the handle table, protocol and store as the crate
`ramfs_host` ([`userland/fs_proofs/ramfs_host/src/lib.rs:25-30`](../fs_proofs/ramfs_host/src/lib.rs#L25-L30 "path")) and drives it through the request handlers: owner
shares and reaping, file and store limits, and random requests that must all
be answered within the limits. `seq_wire_proofs` feeds the request decode
well-formed and malformed input ([`userland/seq_wire_proofs/src/lib.rs:29`](../seq_wire_proofs/src/lib.rs#L29 "capsule_ramfs")).

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist and verification](docs/release.md)
