# syscall and usercopy

`src/syscall/` is the kernel boundary with userland: it defines the syscall numbers, takes the raw register block an architecture shim hands it, resolves the capability of the caller for that call (or refuses with `EPERM`), and routes to the handler. `src/usercopy/` is the one checked way those handlers touch user memory: it validates a user pointer, walks the page tables, and copies bytes across the privilege boundary with bounds and access checks.

Every syscall passes through one capability check. A call whose capability does not resolve is denied before any handler runs.

## One call, one capability check

```mermaid
flowchart TB
    shim["arch syscall shim<br/>arch/x86_64/syscall/manager/entry.rs:24"] --> hs["handle_syscall<br/>syscall/entry.rs:29"]
    hs --> num["from_u64(id)<br/>numbers/convert.rs:24"]
    num -->|unknown| foreign["process::foreign::redirect (or ENOSYS)"]
    num -->|known| disp["dispatch(number, args)<br/>contract/dispatch.rs:35"]
    disp --> res["Capability::resolve<br/>contract/capability.rs:39"]
    res -->|none| eperm["SyscallResult::error(EPERM)"]
    res -->|ok| route["router fan-out<br/>dispatch/router/entry.rs:25"]
    route --> handler["one of ~65 microkernel/ handlers"]
    handler -->|touch user memory| uc["usercopy: copy_from_user / read_user_bytes"]
```

An architecture shim (outside this module) calls `handle_syscall` with the number and the six argument registers. The number is mapped to a `SyscallNumber`; an unknown number is parked for the supervisor of the caller as a foreign frame, or answered `ENOSYS`. A known number goes to `dispatch`, which resolves the capability of the caller and refuses with `EPERM` if it does not resolve, then routes to one of the per-syscall handlers. Handlers that read or write user buffers do so only through `usercopy`.

## syscall subtree

```
src/syscall/
  entry.rs          handle_syscall: the shim entry, validates and accounts
  numbers/          defs.rs (SyscallNumber, 176 of them), convert.rs (from_u64)
  contract/         dispatch.rs (the single dispatch), capability.rs (resolve), args.rs
  dispatch/         router/ (fan-out), crypto/, helpers
  microkernel/      ~65 handler files: app_install, attest, dma, pci, store_*, tty, ipc/, ...
  caps/, abi/, types/, validation/
```

| Item | Where | What it does |
|---|---|---|
| `handle_syscall` | [`src/syscall/entry.rs:29`](../../src/syscall/entry.rs#L29 "handle_syscall") | The shim entry: validate the id, account, call dispatch. |
| `dispatch` | [`src/syscall/contract/dispatch.rs:35`](../../src/syscall/contract/dispatch.rs#L35 "dispatch") | The single dispatch path; resolves capability or returns `EPERM` (`:32-39`). |
| `struct Capability` | `src/syscall/contract/capability.rs:34` | The per-call resolved capability. |
| `Capability::resolve` | [`src/syscall/contract/capability.rs:41`](../../src/syscall/contract/capability.rs#L41 "resolve") | Resolve the token of the caller against the syscall. |
| `struct SyscallArgs` | [`src/syscall/contract/args.rs:21`](../../src/syscall/contract/args.rs#L21 "SyscallArgs") | The raw six-register argument block. |
| `enum SyscallNumber` | [`src/syscall/numbers/defs_last.rs:10`](../../src/syscall/numbers/defs_last.rs#L10 "SyscallNumber") | The 230 syscall numbers (FourCC tags), listed in `defs.rs`, `defs_more.rs` and `defs_last.rs`. |
| `from_u64` | [`src/syscall/numbers/convert.rs:24`](../../src/syscall/numbers/convert.rs#L24 "from_u64") | Map a raw id to a `SyscallNumber` or none. |
| `struct SyscallResult` | [`src/syscall/types/result.rs:19`](../../src/syscall/types/result.rs#L19 "SyscallResult") | The result: value, capability consumed, and an audit flag the kernel no longer reads. |
| `handle_syscall_dispatch` | [`src/syscall/dispatch/router/entry.rs:25`](../../src/syscall/dispatch/router/entry.rs#L25 "handle_syscall_dispatch") | Fan out a resolved call to its handler. |

## usercopy

```
src/usercopy/
  copy.rs           copy_from_user / copy_to_user (slices)
  bytes.rs          read_user_bytes / write_user_bytes
  value.rs          typed read_user_value / write_user_value
  string.rs         bounded NUL-terminated string read
  validate.rs       validate_user_read / validate_user_write
  walk/             the page-table walk that backs validation
  buffer.rs, direct.rs, policy.rs, error.rs
```

| Item | Where | What it does |
|---|---|---|
| `copy_from_user` | [`src/usercopy/copy.rs:27`](../../src/usercopy/copy.rs#L27 "copy_from_user") | Copy a user slice into the kernel. |
| `copy_to_user` | [`src/usercopy/copy.rs:34`](../../src/usercopy/copy.rs#L34 "copy_to_user") | Copy a kernel slice out to user. |
| `read_user_bytes` | [`src/usercopy/bytes.rs:27`](../../src/usercopy/bytes.rs#L27 "read_user_bytes") | Read a user buffer into a `Vec<u8>`. |
| `read_user_value<T>` | [`src/usercopy/value.rs:25`](../../src/usercopy/value.rs#L25 "read_user_value") | Typed read of a `Copy` value. |
| `read_user_string` | [`src/usercopy/string.rs:26`](../../src/usercopy/string.rs#L26 "read_user_string") | Bounded NUL-terminated string read. |
| `validate_user_read` / `validate_user_write` | [`src/usercopy/validate.rs:26`](../../src/usercopy/validate.rs#L26 "validate_user_read") / `:30` | Check a user range is readable / writable. |
| `enum UsercopyError` | [`src/usercopy/error.rs:20`](../../src/usercopy/error.rs#L20 "UsercopyError") | The shared failure type. |

## Wiring

- **syscall** is called by the per-architecture shim (`arch/x86_64/syscall/manager/entry.rs:24`), and calls into [capabilities](capabilities.md) (the token resolver), [ipc](ipc.md) (the IPC handlers), [usercopy](#usercopy) (every handler that touches user memory), [process](process.md) (accounting, current pid, and foreign redirect for unknown numbers), [memory](memory.md), [hardware](hardware.md) (the dma/pci/device handlers) and [security](security.md).
- **usercopy** is the shared helper every syscall handler uses to touch user memory; it calls into [memory](memory.md) for the page-table walk and [process](process.md) for the current address space. The `api.rs` of [memory](memory.md) itself also calls `copy_from_user`.

## See also

- [System calls](../kernel/syscalls.md) and the [syscall ABI](../abi/syscalls.md): the behavior and the published numbers.
- [capabilities](capabilities.md): what `resolve` checks against.
- [ipc](ipc.md): the message-passing handlers dispatch routes to.
- [Capabilities](../abi/capabilities.md): the capability bits as published.
