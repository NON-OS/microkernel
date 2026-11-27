# capsule_clipboard

## Role

`capsule_clipboard` is the userland clipboard service. It runs as a CPL=3
capsule holding a bounded FIFO of recently-copied entries, addressable by
content type. Any other capsule that needs cut/copy/paste talks to it
over IPC; the kernel never carries clipboard bytes itself. Idle entries
self-clear after a configurable timeout so a left-open window does not
leak its last selection forever. The handbook page is
[System apps and services](../../docs/handbook/apps/system-apps.md).

```text
copying capsule (terminal, text_editor, ...)
    |
    | OP_COPY  (content_type + bytes)
    v
capsule_clipboard (this capsule)
    ^   |
    |   |  OP_PASTE
    |   v
pasting capsule (terminal, text_editor, ...)
```

## Microkernel contract

- `MkIpcRecvFrom` on port `4414` waits for incoming requests.
- `MkIpcReply` returns each response to its sender.
- `MkTimeMillis` reads the wall clock to drive the idle-timeout
  privacy invariant.
- `MkYield` backs off when no request is pending.
- `MkExit` is the only termination path.

## Interface contract

| Op | Value | Purpose |
|---|---|---|
| `OP_HEALTHCHECK` | 0x0001 | liveness ping, returns status only |
| `OP_COPY` | 0x0002 | hold a `content_type:u32 + bytes` entry, replacing (and wiping) the earlier entry of that type |
| `OP_PASTE` | 0x0003 | recall the entry of a given content type |
| `OP_CLEAR` | 0x0006 | wipe every entry immediately |
| `OP_GENERATION` | 0x0008 | how many times the clipboard changed, and whether the caller made its entry; no content |
| `OP_CLEAR_IF` | 0x0009 | clear the caller's own entry while it is still the generation it names |

Who is served. The registry gives this endpoint no capability of its own,
so any capsule holding IPC reaches it. OP_COPY, OP_PASTE and OP_CLEAR are
served only to the caller at hand: the process that owns the focused
window, as the window manager answers OP_QUERY_FOCUS, or the desktop
shell, compared by thread group (MkThreadGroup) so any thread of the app
counts. Anyone else, or anyone at all when the window manager does not
answer, gets E_ACCES and the entry is left as it was. OP_CLEAR_IF is held
to the process that made the current entry (E_ACCES, or E_STALE once the
generation moved on). The health check and the generation tell nothing of
the content and are answered to anyone. The attack suite's deputy-escape
row pastes and copies from the background and must be refused.

0x0004 (list every entry), 0x0005 (recall an entry by index) and 0x0007
(set the idle clear's timeout, 0 turning it off) are retired: no client
asked for them, and since any capsule holding IPC reaches this port, they
let any capsule read back every past copy and keep it past the idle
clear. They answer E_BAD_OP and are never reused (`RETIRED_OPS`).

## Authority

`Capsule.mk` declares `CAPSULE_REQUIRED_CAPS := 0x18`, which decodes to
exactly:

| Bit | Capability | Purpose |
|---|---|---|
| 0x08 | IPC | recv/send on port `4414` |
| 0x10 | Memory | heap allocation for clipboard entries |

`MkTimeMillis` needs only a valid token, no capability bit.
`Debug` is **deliberately absent**: the NO LOGS / NO TRACES posture
refuses any serial surface and the capsule emits no `MkDebug` markers.
No `Driver`, `Mmio`, `Irq`, `Dma`, `Pio`, `Network`, `Crypto`,
`FileSystem`, `Hardware`, `Admin`, `RegisterService` or any Graphics
capability is requested.

## Privacy posture

| Invariant | How `capsule_clipboard` honors it |
|---|---|
| NO LOGS | Debug cap dropped from the mask; no `MkDebug` call in any file; `debug_tag` in the kernel spawn spec is the empty string. |
| NO TRACES | Idle entries self-clear after the configurable timeout (default 10 min). No persistent identifier, no on-disk record, no IPC service publishes the entry list outside this capsule. |
| EPHEMERAL | Zero files. All state lives in a `VecDeque<Entry>` that vanishes on capsule exit. Total bytes bounded by `MAX_TOTAL_BYTES = 256 KiB`. |
| NOT LINUX | NONOS Mk-tag syscall ABI. The wire is the 20-byte `MAGIC=0x43424930` header (NONOS clipboard); no POSIX shapes. |
| PRIVACY MICROKERNEL | Capability mask is two bits. Refuses Network, FileSystem, every Graphics/Driver cap. Any compromise stays bounded by IPC + heap with no path to disk, devices, or other capsules' memory. |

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

## Wire format

20-byte header followed by a typed payload. Magic
`0x4342_4930` (`'CBI0'`, NONOS ClipBoard Interface v0).
All multi-byte fields are little-endian.

Header layout (fixed at `HDR_LEN = 20`):

```text
0    4 magic        u32
4    2 version      u16
6    2 op           u16
8    2 flags        u16
10   2 reserved     u16
12   4 request_id   u32
16   4 payload_len  u32
```

Response always starts with a 4-byte `status: i32` (0 on success,
negative errno on failure). Op-specific data follows the status when
applicable (see per-handler files for layout).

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

## Release target

x86_64-nonos-user. Cross-compiled with the kernel-pinned nightly
toolchain under `userland/x86_64-nonos-user.json`. `aarch64-nonos-user`
and `riscv64-nonos-user` are architecture-ready but not yet validated
for this capsule.

## Release evidence

The kernel `cargo check --features microkernel-core,nonos-production,nonos-capsule-clipboard`
must compile clean. The capsule's own
`cd userland/capsule_clipboard && cargo build --release --target ../x86_64-nonos-user.json`
must produce a signed ELF whose SHA matches the embedded manifest
`nonos-data/trust/capsules/clipboard.manifest.bin`.

## Release checklist

- [x] Every file ≤ 75 LOC (max is 60)
- [x] 15-line license header on every file
- [x] No inline comments past the license header
- [x] `Capsule.mk` with `CAPSULE_REQUIRED_CAPS`, slug, handle, endpoints
- [x] Capability mask audited (`0x18` = IPC + Memory, no
  Debug, no Network, no FileSystem)
- [x] Kernel mirror at `src/userspace/capsule_clipboard/`
- [x] Cert + manifest baked into `nonos-data/trust/capsules/`
- [x] Spawn wired through `src/userspace/init/spawn_plan/`
- [x] Idle-timeout privacy auto-clear (10 min, fixed)
- [x] Every entry's bytes wiped when it goes (evicted, replaced, cleared
  or expired)
- [x] Bounded depth + bounded total bytes (no unbounded growth)
- [x] Typed errno surface (no silent failures)
- [x] No `try_into().unwrap()` in decode path (replaced with explicit
  bounds-checked LE decoders)
- [ ] QEMU spawn-verify with `OP_HEALTHCHECK` reply on serial
  (blocked by the OVMF ExitBootServices `#PF` boot escalation)

## Explicit non-goals today

- No persistence across capsule restart. Intentional: it matches the
  EPHEMERAL posture. A "remember after reboot" pin would require an
  explicit user authorization flow and an encrypted-at-rest backing
  store; deferred.
- No multi-user separation. The capsule serves whatever caller can
  reach its port, and the entries are the person's, served to whichever
  app they are working in (see who is served, above).
- No content sanitization. Bytes go in and come back unchanged; the
  caller is responsible for character-set handling.
- No drag-and-drop. That belongs in the compositor + toolkit layer,
  not in this service.

## Verification

- `nonos-ci/run-static-checks.sh` clean (per-capsule one-function-per-file
  enforcement, capability mask, README contract sections).
- `userland/clipboard_proofs` runs the real protocol, router, handlers
  and entries on the host.
- `make nonos-mk-host-trust-verify` verifies
  the baked `clipboard.manifest.bin` against the trust anchor.
- Kernel cargo check matrix passes with `nonos-capsule-clipboard` on
  top of `microkernel-core,nonos-production`.
