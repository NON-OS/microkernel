# Errors

What a failed NONOS syscall returns, the codes the handlers use, and every errno name the kernel defines.

## How an error comes back

A call returns a signed 64-bit value in the return register. Zero or more is success. A negative value is an errno with its sign flipped: `SyscallResult::error` stores `-errno` ([`src/syscall/types/result.rs:36-38`](../../src/syscall/types/result.rs#L36-L38 "error")). The microkernel handlers return negative `i64` constants directly, as the header of their errno file says ([`src/syscall/microkernel/errnos.rs:18-21`](../../src/syscall/microkernel/errnos.rs#L18-L21 "i64")). So `EINVAL` arrives as -22. `abi/syscalls.toml` publishes `errno_negative` and an `errno_range` of -4095 to -1 ([`abi/syscalls.toml:17-21`](../../abi/syscalls.toml#L17-L21 "errno_range")).

Two refusals come before any handler, and a third before most:

- An unknown number is `ENOSYS`, -38 ([`src/arch/x86_64/syscall/manager/entry.rs:59-73`](../../src/arch/x86_64/syscall/manager/entry.rs#L59-L73 "ENOSYS")). On x86_64 a [foreign process](../overview/glossary-dma-pool.md#foreign-process) is the exception: its unknown number goes to its supervisor, which chooses the answer.
- A call that the [capabilities](../overview/glossary-boot-root-record.md#capability) of the caller do not admit is `EPERM`, -1, from the contract `dispatch` ([`src/syscall/contract/dispatch.rs:35-41`](../../src/syscall/contract/dispatch.rs#L35-L41 "dispatch")).
- A register too wide for the field it carries is `EINVAL`, -22, where the dispatch reads it with `u32_arg` or one of its siblings and refuses rather than truncates ([`src/syscall/microkernel/narrow.rs:23-35`](../../src/syscall/microkernel/narrow.rs#L23-L35 "u32_arg")). The IPC calls are the exception: there `resolve_for_recv` and the send path treat an endpoint number too wide for a port as one that names no endpoint, and the call fails as for any unknown endpoint ([`src/syscall/microkernel/ipc/inbox_name.rs:32-44`](../../src/syscall/microkernel/ipc/inbox_name.rs#L32-L44 "resolve_for_recv")).

The names and numbers are those of Linux on x86_64. `posix.rs` says it holds the standard POSIX errnos 1 to 40 and the aliases `EWOULDBLOCK` and `EDEADLOCK` ([`src/syscall/types/errnos/posix.rs:62`](../../src/syscall/types/errnos/posix.rs#L62 "EDEADLOCK")). Every value in the three errno files of the kernel was compared with the errno table of a Linux x86_64 host and matches it.

## Parts

- [The codes handlers return](errors-handlers.md)
- [Every errno the kernel defines: 1 to 40, from `posix.rs`](errors-posix.md)
- [Every errno the kernel defines: 42 to 87, from `io.rs`](errors-io.md)
- [Every errno the kernel defines: 88 to 133, from `net.rs`](errors-net.md)

## Limits

- On 2026-12-20 `abi/syscalls.toml` publishes 26 codes ([`abi/syscalls.toml:21`](../../abi/syscalls.toml#L21 "errors")) and leaves out 10 of the 27 microkernel constants ([`src/syscall/microkernel/errnos.rs:22-58`](../../src/syscall/microkernel/errnos.rs#L22-L58 "ERRNO_PERM")): `EFBIG`, `ENOSPC`, `EPIPE`, `EBADMSG`, `EOPNOTSUPP`, `ENETDOWN`, `ETIMEDOUT`, `EALREADY`, `EINPROGRESS` and `ESTALE`. It also leaves out `ENODATA`, `EPROTO` and `EMSGSIZE`, which the time and crypto calls return. A toolchain that reads only that file will not have names for them.
- `abi/syscalls.toml` lists `errno_range` down to -4095, but no value the kernel defines is below -133.
- When no microkernel group handles a number, `route_tail` returns -1, which reads as `EPERM`; no published number reaches that path on 2026-12-20 ([`src/syscall/microkernel/dispatch/route.rs:59-75`](../../src/syscall/microkernel/dispatch/route.rs#L59-L75 "route_tail")).

## See also

- [The NONOS ABI](README.md)
- [Syscalls](syscalls.md)
- [Broker](broker.md)
- [IPC](ipc.md)
- [abi/syscalls.toml](../../abi/syscalls.toml)
