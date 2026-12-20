# capsule_clipboard: contracts and authority

This page covers the microkernel contract, the interface contract,
authority, privacy posture, and the wire format.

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
| `OP_CLEAR_IF` | 0x0009 | clear the entry of the caller while it is still the generation it names |

Who is served. The registry gives this endpoint no capability of its own,
so any capsule holding IPC reaches it. OP_COPY, OP_PASTE and OP_CLEAR are
served only to the caller at hand: the process that owns the focused
window, as the window manager answers OP_QUERY_FOCUS, or the desktop
shell, compared by thread group (MkThreadGroup) so any thread of the app
counts. Anyone else, or anyone at all when the window manager does not
answer, gets E_ACCES and the entry is left as it was. OP_CLEAR_IF is held
to the process that made the current entry (E_ACCES, or E_STALE once the
generation moved on). The health check and the generation tell nothing of
the content and are answered to anyone. The attack suite deputy-escape
row pastes and copies from the background and must be refused.

0x0004 (list every entry), 0x0005 (recall an entry by index) and 0x0007
(set the timeout of the idle clear, 0 turning it off) are retired: no client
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
