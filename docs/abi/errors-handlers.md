# Errors: the codes handlers return

This page lists the 24 constants the microkernel handlers return, and the calls that map their failures onto other codes.

## The codes handlers return

The microkernel handlers return these 24 constants, `ERRNO_PERM` to `ERRNO_STALE` ([`src/syscall/microkernel/errnos.rs:22-54`](../../src/syscall/microkernel/errnos.rs#L22-L54 "ERRNO_PERM")). Published says whether `abi/syscalls.toml` lists the code in its `[errors]` table, which runs from `EPERM` to `ETIMEDOUT`; 12 of its 30 entries are not in this set ([`abi/syscalls.toml:22-51`](../../abi/syscalls.toml#L22-L51 "EPERM")). Where the source gives a reason beside a constant, the meaning here is that reason.

| Constant | Name | Value | Published | Meaning |
|---|---|---|---|---|
| `ERRNO_PERM` | `EPERM` | -1 | yes | The caller lacks a capability, does not own the object, or is not its parent. A refusal by the capability check is the same value. |
| `ERRNO_NOENT` | `ENOENT` | -2 | yes | No such [inbox](../overview/glossary-hardware-broker.md#inbox), service, file or record. |
| `ERRNO_IO` | `EIO` | -5 | yes | The volume or the disk under it could not do what was asked. |
| `ERRNO_CHILD` | `ECHILD` | -10 | yes | `MkWait` named a process that is not the child of the caller. |
| `ERRNO_AGAIN` | `EAGAIN` | -11 | yes | No disk is chosen yet, because the USB driver is still looking, or a supervisor already hosts as many guests as it may; ask again. |
| `ERRNO_NOMEM` | `ENOMEM` | -12 | yes | Out of memory, address space, slots or table room. |
| `ERRNO_ACCES` | `EACCES` | -13 | yes | Access refused, for example a receive on an [endpoint](../overview/glossary-dma-pool.md#endpoint) another process owns. |
| `ERRNO_FAULT` | `EFAULT` | -14 | yes | A user pointer is not mapped, or not writable where the kernel must write; from the store calls, a device fault. |
| `ERRNO_BUSY` | `EBUSY` | -16 | yes | Already claimed or registered, or the target inbox is full. |
| `ERRNO_EXIST` | `EEXIST` | -17 | yes | The endpoint or volume to create already exists. |
| `ERRNO_NODEV` | `ENODEV` | -19 | yes | No such device, or the device or service behind the call is gone. |
| `ERRNO_INVAL` | `EINVAL` | -22 | yes | An argument is out of range, or wider than its field. |
| `ERRNO_NOTTY` | `ENOTTY` | -25 | yes | `MkTtyQuery` asked about a stream that is not on a terminal. |
| `ERRNO_FBIG` | `EFBIG` | -27 | no | A stream fed more bytes than the length named at its start. |
| `ERRNO_NOSPC` | `ENOSPC` | -28 | yes | The volume has no room for the bytes still to come. |
| `ERRNO_RANGE` | `ERANGE` | -34 | yes | A DMA map whose device address a 32-bit descriptor cannot carry. |
| `ERRNO_NOSYS` | `ENOSYS` | -38 | yes | Not available here: port I/O and the foreign-process calls on aarch64 and riscv64. |
| `ERRNO_BADMSG` | `EBADMSG` | -74 | no | The file to import is not the one its digest pins. |
| `ERRNO_NOTSUP` | `EOPNOTSUPP` | -95 | yes | Unsupported flags or mode, a battery charge the kernel cannot read, or a copy spawned by a parent that registers its service. |
| `ERRNO_NETDOWN` | `ENETDOWN` | -100 | no | A network tool was asked for, and the [boot profile](../overview/glossary-amnesic-boot.md#boot-profile) runs no network: Air-Gapped, Safe Mode or Recovery. |
| `ERRNO_TIMEDOUT` | `ETIMEDOUT` | -110 | yes | A receive, call or wait ran out its timeout, or a block device did not answer. |
| `ERRNO_ALREADY` | `EALREADY` | -114 | no | The file was imported and verified before; nothing to feed. |
| `ERRNO_INPROGRESS` | `EINPROGRESS` | -115 | no | A stream finished before every byte came; what came is kept. |
| `ERRNO_STALE` | `ESTALE` | -116 | no | The [claim epoch](../overview/glossary-claim-epoch.md#claim-epoch) is not the current one: the device was released and claimed again. |

Some calls map their own failures onto these codes:

- `store_errno` gives `MSWR` and `MSRR` one table: no disk is `ENODEV`, a refused caller `EACCES`, a driver not ready `ETIMEDOUT`, a request outside the disk `EINVAL`, and the rest `EFAULT` ([`src/syscall/microkernel/store_errno.rs:29-41`](../../src/syscall/microkernel/store_errno.rs#L29-L41 "store_errno")). `kernel_proofs` mounts `store_errno` on the host ([`userland/kernel_proofs/src/store_errno/mod.rs:24`](../../userland/kernel_proofs/src/store_errno/mod.rs#L24 "store_errno")); its 3535 host tests passed on 2026-12-21.
- The [broker](../overview/glossary-hardware-broker.md#broker) calls map a missing claim to `EPERM`, a stale claim epoch to `ESTALE`, an unknown device to `ENODEV`, and unsupported flags to `EOPNOTSUPP`; `errno_for` is the DMA map ([`src/syscall/microkernel/dma/errno.rs:24-38`](../../src/syscall/microkernel/dma/errno.rs#L24-L38 "errno_for")). See [Broker](broker.md).
- `map_capsule_error` turns a failure of the crypto [capsule](../overview/glossary-boot-root-record.md#capsule) into `EACCES`, `EINVAL`, `EBADMSG` for a failed authentication, `EIO`, `EMSGSIZE`, `EPROTO`, `ENODEV` or `ESTALE` ([`src/syscall/dispatch/crypto/error.rs:30-47`](../../src/syscall/dispatch/crypto/error.rs#L30-L47 "map_capsule_error")).
- `sys_time_rtc` and `sys_time_millis` return -61, `ENODATA`, written as a bare number, while the kernel has no wall-clock time yet ([`src/syscall/microkernel/time/rtc.rs:35-38`](../../src/syscall/microkernel/time/rtc.rs#L35-L38 "sys_time_rtc"), [`src/syscall/microkernel/time/read.rs:24-27`](../../src/syscall/microkernel/time/read.rs#L24-L27 "sys_time_millis")).
- The surface and input calls keep their own copies of a few values, among them `ESRCH`, 3, when there is no calling process ([`src/syscall/dispatch/router/surface_ops.rs:30-35`](../../src/syscall/dispatch/router/surface_ops.rs#L30-L35 "ESRCH")).
