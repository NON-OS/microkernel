# IPC: the envelope and limits

Part of [IPC](ipc.md).

## The envelope

The kernel keeps each queued message as an `IpcMessage` ([`src/ipc/nonos_channel/message.rs:29`](../../src/ipc/nonos_channel/message.rs#L29 "IpcMessage")). A receiver gets only `data`, and through `MkIpcRecvFrom` the pid of the sender and the time the message was queued ([`src/syscall/microkernel/ipc/recv_from.rs:32`](../../src/syscall/microkernel/ipc/recv_from.rs#L32 "sys_ipc_recv_from")).

| Field | Type | Meaning |
|---|---|---|
| `from` | `String` | Sender, `proc.<pid>` for a capsule ([`src/ipc/nonos_channel/message.rs:30`](../../src/ipc/nonos_channel/message.rs#L30 "from")) |
| `to` | `String` | Destination inbox name ([`src/ipc/nonos_channel/message.rs:31`](../../src/ipc/nonos_channel/message.rs#L31 "to")) |
| `data` | `Vec<u8>` | The payload, at most `MAX_MESSAGE_SIZE` bytes ([`src/ipc/nonos_channel/message.rs:45`](../../src/ipc/nonos_channel/message.rs#L45 "MAX_MESSAGE_SIZE")) |
| `timestamp_ms` | `u64` | Time the message was built ([`src/ipc/nonos_channel/message.rs:49`](../../src/ipc/nonos_channel/message.rs#L49 "timestamp_millis")) |
| `correlation` | `u64` | Token pairing a reply with its call; 0 for a plain send ([`src/ipc/nonos_channel/message.rs:57`](../../src/ipc/nonos_channel/message.rs#L57 "correlation")) |
| `stamp` | `Option<(u64, u64)>` | The developer workbench of the sender and its generation, or none ([`src/ipc/nonos_channel/message.rs:39`](../../src/ipc/nonos_channel/message.rs#L39 "stamp")) |
| `checksum64` | `u64` | Keyed BLAKE3 over the names, time and payload ([`src/ipc/nonos_channel/hash.rs:51`](../../src/ipc/nonos_channel/hash.rs#L51 "new_keyed")) |

## Limits

These bound what one caller can make the kernel hold. A message the inbox has no slot or byte budget for is refused as a full queue ([`src/ipc/nonos_inbox/inbox/traffic.rs:34`](../../src/ipc/nonos_inbox/inbox/traffic.rs#L34 "admitted")): `EAGAIN` to a sender by endpoint ([`src/ipc/kernel_ipc.rs:65`](../../src/ipc/kernel_ipc.rs#L65 "EAGAIN")), `EBUSY` to a send by pid or a reply ([`src/syscall/microkernel/ipc/send_to_pid.rs:67`](../../src/syscall/microkernel/ipc/send_to_pid.rs#L67 "ERRNO_BUSY"), [`src/syscall/microkernel/ipc/reply_deliver.rs:33`](../../src/syscall/microkernel/ipc/reply_deliver.rs#L33 "ERRNO_BUSY")). `abi/syscalls.toml` publishes the same message size as `max_ipc_msg` ([`abi/syscalls.toml:50`](../../abi/syscalls.toml#L50 "max_ipc_msg")).

| Constant | Value | Meaning | File |
|---|---|---|---|
| `MAX_MESSAGE_SIZE` | 1048576 | Largest payload, 1 MiB | [`src/ipc/nonos_channel/limits.rs:26`](../../src/ipc/nonos_channel/limits.rs#L26 "MAX_MESSAGE_SIZE") |
| `DEFAULT_INBOX_CAPACITY` | 1024 | Messages an inbox holds by default | [`src/ipc/nonos_inbox/registry.rs:36`](../../src/ipc/nonos_inbox/registry.rs#L36 "DEFAULT_INBOX_CAPACITY") |
| `MIN_INBOX_CAPACITY` | 16 | Smallest inbox | [`src/ipc/nonos_inbox/registry.rs:37`](../../src/ipc/nonos_inbox/registry.rs#L37 "MIN_INBOX_CAPACITY") |
| `MAX_INBOX_CAPACITY` | 65536 | Largest inbox | [`src/ipc/nonos_inbox/registry.rs:38`](../../src/ipc/nonos_inbox/registry.rs#L38 "MAX_INBOX_CAPACITY") |
| `TOTAL_BYTES_MAX` | 100663296 | Bytes all inboxes together hold, 96 MiB | [`src/ipc/nonos_inbox/budget/limits.rs:20`](../../src/ipc/nonos_inbox/budget/limits.rs#L20 "TOTAL_BYTES_MAX") |
| `INBOX_BYTES_MAX` | 16777216 | Bytes one inbox holds, 16 MiB | [`src/ipc/nonos_inbox/budget/limits.rs:21`](../../src/ipc/nonos_inbox/budget/limits.rs#L21 "INBOX_BYTES_MAX") |
| `SHARE_BYTES_MAX` | 8388608 | Bytes one sender may hold in one inbox, 8 MiB | [`src/ipc/nonos_inbox/budget/limits.rs:22`](../../src/ipc/nonos_inbox/budget/limits.rs#L22 "SHARE_BYTES_MAX") |
| `MESSAGE_OVERHEAD` | 128 | Bytes charged per message beyond its payload and names | [`src/ipc/nonos_inbox/budget/limits.rs:50`](../../src/ipc/nonos_inbox/budget/limits.rs#L50 "MESSAGE_OVERHEAD") |
| `NAME_MAX` | 64 | Longest service name `MSVL` and `MSVR` take | [`src/syscall/microkernel/ipc/lookup.rs:28`](../../src/syscall/microkernel/ipc/lookup.rs#L28 "NAME_MAX"), [`register.rs:32`](../../src/syscall/microkernel/ipc/register.rs#L32 "NAME_MAX") |
| `MAX_SERVICES` | 256 | Endpoints the registry holds | [`src/services/registry.rs:67`](../../src/services/registry.rs#L67 "MAX_SERVICES") |
| `STDIN_CAPACITY` | 64 | Messages a `stdin.<pid>` inbox holds | [`src/kernel_core/process_spawn/capsule_spawn/runner/install/own_inboxes.rs:29`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/own_inboxes.rs#L29 "STDIN_CAPACITY") |
