# capsule_user_files

## Role

The user-files broker, the `user_files` service. It keeps the Documents,
Downloads, Music, Pictures and Videos folders of the person on the encrypted
data volume and answers every open, read, write, rename and listing of them
([`userland/nonos_user_files/src/tree/mod.rs:30-38`](../nonos_user_files/src/tree/mod.rs#L30-L38 "FOLDERS")). The logic is
[`nonos_user_files`](../nonos_user_files/README.md); this capsule is its IPC
loop and the kernel calls under it.

```text
native app (FileSystem)        capsule_linux (ForeignExec, for a
        |                      program whose policy grants FILES_USER)
        |  NOUF requests, service:4424:user_files
        v
capsule_user_files -- tree, chunks, commits (nonos_user_files)
        |
        | MkUserObjPut / Read / Size / Drop, objects by number
        v
data volume, /u/<low byte>/<number> (src/fs/blockfs_volume/user_obj)
```

## Endpoint and authority

| Item | Value |
|---|---|
| Service endpoint | `service:4424:user_files` ([`userland/capsule_user_files/Capsule.mk:8`](Capsule.mk#L8 "CAPSULE_SERVICE_ENDPOINT")) |
| Reply endpoint | `reply:4425:endpoint.user_files.reply` ([`userland/capsule_user_files/Capsule.mk:9`](Capsule.mk#L9 "CAPSULE_REPLY_ENDPOINT")) |
| Capabilities | `0x10000000018`: IPC, Memory and UserFiles ([`userland/capsule_user_files/Capsule.mk:13`](Capsule.mk#L13 "CAPSULE_REQUIRED_CAPS")) |
| Callers | any process holding FileSystem or ForeignExec ([`userland/capsule_user_files/src/desk.rs:26-45`](src/desk.rs#L26-L45 "may_use")) |

No Debug, no FileSystem, no StreamImport, no network, no Keyring. UserFiles
is this capsule alone: it is in the set the kernel keeps out of the ambient
capabilities ([`src/process/core/table/ambient.rs:52`](../../src/process/core/table/ambient.rs#L52 "UserFiles")) and in the list no nsh ceiling may hold
([`userland/nsh_roles/src/caps.rs:50-55`](../nsh_roles/src/caps.rs#L50-L55 "FORBIDDEN")). Each object call needs UserFiles and names an object by
number, never by path ([`src/syscall/microkernel/data/user_obj.rs:17-26`](../../src/syscall/microkernel/data/user_obj.rs#L17-L26 "MkUserObjPut")).

## Microkernel contract

- `MkIpcRecvFrom` on port 4424, waiting at most 100 ms so an owed commit is
  never late by more; `MkIpcReply` answers the sender
  ([`userland/capsule_user_files/src/runner.rs:31-58`](src/runner.rs#L31-L58 "WAIT_MS")).
- `MkCapCheck` on every request: the sender must hold FileSystem (bit 6) or
  ForeignExec (bit 32), else `EACCES` before its request is read. No verdict
  is kept ([`userland/nonos_user_files/src/serve.rs:31-37`](../nonos_user_files/src/serve.rs#L31-L37 "may_use")).
- `MkPidAlive` every 2000 ms: a client that ended has its files closed
  ([`userland/capsule_user_files/src/runner.rs:36`](src/runner.rs#L36 "REAP_MS")).
- `MkUserObjPut`, `MkUserObjRead`, `MkUserObjSize`, `MkUserObjDrop`; a negative
  return becomes the errno ([`userland/capsule_user_files/src/volume.rs:27-53`](src/volume.rs#L27-L53 "answer")).
- `MkTimeMillis` for file times, `MkUptimeMs` for when a commit is due
  ([`userland/capsule_user_files/src/desk.rs:33-39`](src/desk.rs#L33-L39 "now_ns")).

## Wire

A message is a 16-byte header, magic `NOUF`, version 1, op, request id and
body length, all little-endian; a body that is not exactly that length is
refused ([`userland/nonos_user_files/src/wire/header.rs:21-52`](../nonos_user_files/src/wire/header.rs#L21-L52 "HEADER")). A bad header is answered with
`EBADMSG` under op 0 and id 0 ([`userland/nonos_user_files/src/serve.rs:32-34`](../nonos_user_files/src/serve.rs#L32-L34 "EBADMSG")). A reply carries the same header,
then a signed 32-bit status (0 or a negated errno), then the data
([`userland/nonos_user_files/src/wire/reply.rs:29-45`](../nonos_user_files/src/wire/reply.rs#L29-L45 "fail")). The 16 ops are `STAT`, `OPEN`, `CLOSE`, `READ`, `WRITE`,
`FSTAT`, `FTRUNCATE`, `FSYNC`, `TRUNCATE`, `RENAME`, `UNLINK`, `MKDIR`, `RMDIR`,
`LIST`, `SETATTR` and `STATFS` ([`userland/nonos_user_files/src/wire/op.rs:20-51`](../nonos_user_files/src/wire/op.rs#L20-L51 "STAT")), served in
[`userland/nonos_user_files/src/serve.rs:47-95`](../nonos_user_files/src/serve.rs#L47-L95 "answer").

## Limits

| Bound | Value | Source |
|---|---|---|
| One read or write | 256 KiB | `IO_MAX` ([`userland/nonos_user_files/src/limits.rs:33`](../nonos_user_files/src/limits.rs#L33 "IO_MAX")) |
| One message | 256 KiB plus 4096 bytes | `MESSAGE_MAX` ([`userland/nonos_user_files/src/wire/mod.rs:47`](../nonos_user_files/src/wire/mod.rs#L47 "MESSAGE_MAX")) |
| Chunk, and one object | 1 MiB | `CHUNK` ([`userland/nonos_user_files/src/limits.rs:20`](../nonos_user_files/src/limits.rs#L20 "CHUNK")) |
| Name, path | 255 bytes, 4096 bytes | ([`userland/nonos_user_files/src/limits.rs:22-24`](../nonos_user_files/src/limits.rs#L22-L24 "NAME_MAX")) |
| Files and directories | 65 536 | `MAX_NODES` ([`userland/nonos_user_files/src/limits.rs:26`](../nonos_user_files/src/limits.rs#L26 "MAX_NODES")) |
| Largest file, default quota | 64 GiB each | ([`userland/nonos_user_files/src/limits.rs:28`](../nonos_user_files/src/limits.rs#L28 "MAX_FILE"), [`userland/nonos_user_files/src/limits.rs:42`](../nonos_user_files/src/limits.rs#L42 "DEFAULT_QUOTA")) |
| Changed chunks held in RAM | 16 | `DIRTY_CHUNKS` ([`userland/nonos_user_files/src/limits.rs:31`](../nonos_user_files/src/limits.rs#L31 "DIRTY_CHUNKS")) |
| Open files | 256 per client, 4096 in all | ([`userland/nonos_user_files/src/limits.rs:35-36`](../nonos_user_files/src/limits.rs#L35-L36 "HANDLES")) |
| Entries per listing reply | 512 | `LIST_MAX` ([`userland/nonos_user_files/src/limits.rs:44`](../nonos_user_files/src/limits.rs#L44 "LIST_MAX")) |
| Heap of the capsule | 96 MiB | `HEAP` ([`userland/capsule_user_files/src/main.rs:34`](src/main.rs#L34 "HEAP")) |

## Lifecycle

`_start` sizes the heap at 96 MiB and exits with status 1 if that fails
([`userland/capsule_user_files/src/main.rs:37-41`](src/main.rs#L37-L41 "heap_init_sized")). The loop serves one request, then commits if a commit is
owed and due on the monotonic clock
([`userland/nonos_user_files/src/broker/mod.rs:100-109`](../nonos_user_files/src/broker/mod.rs#L100-L109 "tick")); a change waits at most 500 ms for its
commit ([`userland/nonos_user_files/src/broker/mod.rs:41`](../nonos_user_files/src/broker/mod.rs#L41 "GRACE_NS")).

## Privacy and persistence

Everything is on the data volume: on an installed machine with keeping on,
across reboots, sealed under the key of the machine; on a live boot, or one
that keeps nothing yet, in the RAM copy of the volume, gone at power off.
Objects are stored as `/u/<low byte>/<number>`
([`src/fs/blockfs_volume/user_obj/path.rs:34`](../../src/fs/blockfs_volume/user_obj/path.rs#L34 "path_of")). The capsule holds no Debug, so it writes no log
line about a file. ZeroState wipes memory on every path that powers the
machine off ([`src/security/zerostate/mod.rs:19-22`](../../src/security/zerostate/mod.rs#L19-L22 "terminate")).

## Images

`nonos-capsule-user-files` is in `microkernel-desktop-offline` and so in every
desktop image built on it ([`Cargo.toml:1196`](../../Cargo.toml#L1196 "nonos-capsule-user-files")).

## Release evidence

`userland/user_files_proofs` runs `nonos_user_files` on the host over doubles
for the volume and the kernel: random calls compared with Linux on a temporary
directory, a safe save cut at every write, reboots, two clients, large files,
quota, path escapes, the errno of every op, and fuzzed requests, manifests and
slots. The build of the capsule: `make nonos-mk-user-files`. Signing and
enrolment need its publisher keys (`user_files_publisher_ed25519`,
`user_files_publisher_mldsa65`), made at the key ceremony.
