# capsule_clipboard: lifecycle and operation

This page covers the runtime lifecycle, the failure model, the current
implemented surface, state ownership, and operating rules.

## Runtime lifecycle

1. `_start` initializes the userland heap via `nonos_libc::heap_init`.
2. The server enters `run()` which creates the bounded `Clipboard`
   structure with at most one entry per content type, `MAX_DEPTH=16`
   entries / `MAX_TOTAL_BYTES=256 KiB` /
   `DEFAULT_IDLE_TIMEOUT_MS=600_000` (10 minutes).
3. Each loop iteration:
   - Reads current wall clock via `mk_time_millis`.
   - Calls `clipboard.expire_if_idle(now)`; if the idle timeout has
     elapsed, every entry is dropped immediately.
   - Waits on `mk_ipc_recv_from` for the next request.
   - Routes the request through `handlers::route` and replies to the
     sender with `mk_ipc_reply`. `route` returns a whole reply for every
     input, which `userland/clipboard_proofs` checks against any bytes.

## Failure model

- Heap init failure: exit status `1`.
- Malformed request (bad magic, version or length): typed errno reply
  (E_BAD_MAGIC, E_BAD_VERSION, E_BAD_LEN); no state change.
- Unknown op: E_BAD_OP reply; no state change.
- Payload too large (`> MAX_ENTRY_BYTES`): E_RANGE; entry refused.
- Response buffer too small for a paste reply: E_RANGE; entry kept,
  not delivered.

## Current implemented surface

| Concern | File |
|---|---|
| `_start` + heap init | `main.rs` |
| Wire protocol (magic/version/header) | `protocol/header.rs` |
| Op codes | `protocol/ops.rs` |
| Errno table | `protocol/errno.rs` |
| Limits + timeout bounds | `protocol/limits.rs` |
| Request decode | `protocol/decode.rs` |
| Response encode | `protocol/encode.rs` |
| Entry record | `state/entry.rs` |
| Bounded FIFO + storage ops | `state/clipboard/storage.rs` |
| Idle-clear timer | `state/clipboard/timer.rs` |
| Server loop | `server/runner.rs` |
| Reply builder | `server/respond.rs` |
| Handler router | `server/handlers/router.rs` |
| Per-op handlers | `server/handlers/{health,copy,paste,clear}.rs` |

## State ownership

`Clipboard` (`state/clipboard/types.rs`) owns: bounded `VecDeque<Entry>`,
the total bytes counter, depth + byte caps, last-activity timestamp, and
idle-timeout config. There is no shared static state, no cross-thread
state, and no IPC-visible state outside the documented ops.

## Operating rules

- No inline comments anywhere outside the 15-line license header.
- No `unsafe` blocks (the `_start` extern is unavoidable; nothing else).
- No `panic!`, `unwrap`, `expect`, `todo!`, `unimplemented!`.
- Every file ≤ 75 LOC.
- One function per file where the function is non-trivial; `mod.rs`
  carries re-exports only.
- All wire parsing is bounds-checked; no `try_into().unwrap()`;
  little-endian decode uses explicit indexing.
