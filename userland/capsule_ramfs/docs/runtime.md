# capsule_ramfs: lifecycle, failures, the wire and operating rules

This page covers the runtime lifecycle, the failure model, the surface implemented today, the wire format, state ownership and the operating rules.

## Runtime lifecycle

The capsule starts empty, serves file requests from memory, updates its handle
and content tables, and drops all state when the process exits.

## Failure model

Invalid handle, missing file and invalid payloads return protocol errors
(`EINVAL`, `ENOENT`, `EACCES`, `EMFILE`, `EIO`). A write or truncate past
`MAX_FILE_BYTES`, 2 MiB, gets `EFBIG`; one that would take every file past
`MAX_STORE_BYTES`, 8 MiB, or a create past `MAX_FILES`, 1024, gets `ENOSPC`.
Both are checked before anything is allocated, so a caller-chosen offset
cannot run the 16 MiB heap out ([`src/store/limits.rs`](../src/store/limits.rs)). A frame the decoder
refuses is answered with `EINVAL` under sequence number 0. No kernel fallback
filesystem is invoked.

## Current implemented surface

- Maintains an in-memory file store.
- Handles open/read/write/truncate-style operations through its protocol.
- Keeps handles and file content in capsule-owned memory.
- Has a kernel mirror that embeds and spawns it.

## Wire format

The ramfs wire protocol is an IPC request/reply envelope carrying operation id,
handle/path metadata, byte ranges, and payload bytes. Replies return either
data bytes or a deterministic errno value. The exact layout lives in
`src/protocol`.

## State ownership

The capsule owns file records, handle records, and file bytes. VFS owns
descriptor routing above it. The kernel owns no ramfs bytes and no ramfs handle
table.

## Operating rules

- Treat all state as volatile.
- Bound memory growth and reject requests that exceed capacity.
- Return explicit errors for invalid handles and malformed requests.
- Hold one caller to `PER_OWNER` handles, half the table, so no caller can leave the kernel
  unable to open the /ram file of any process; past it an open answers `EMFILE`.
- Close the handles of a caller that ended without closing them: looked for every two seconds
  while requests arrive, and before any request when the table is full ([`src/handles.rs`](../src/handles.rs),
  [`src/server/reap.rs`](../src/server/reap.rs)). The handles of the kernel (owner 0) are never taken.
- Never add block-device persistence here.
