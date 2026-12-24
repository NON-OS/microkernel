# Errors: every errno the kernel defines, 1 to 40

This page lists the values `src/syscall/types/errnos/posix.rs` defines, the two aliases included; the values from 42 up are on [42 to 87](errors-io.md) and [88 to 133](errors-net.md).

## Every errno the kernel defines

`src/syscall/types/errnos/` names 131 values and two aliases, `EWOULDBLOCK` and `EDEADLOCK` ([`src/syscall/types/errnos/posix.rs:62`](../../src/syscall/types/errnos/posix.rs#L62 "EDEADLOCK")). Most are never returned by a native handler. The kernel defines names and numbers only; the meaning column is the text a Linux C library prints for the number.

### Values 1 to 40, from `posix.rs`

| Name | Value | Published | Meaning |
|---|---|---|---|
| `EPERM` | -1 | yes | Operation not permitted. |
| `ENOENT` | -2 | yes | No such file or directory. |
| `ESRCH` | -3 | yes | No such process. |
| `EINTR` | -4 | yes | Interrupted system call. |
| `EIO` | -5 | yes | Input/output error. |
| `ENXIO` | -6 | yes | No such device or address. |
| `E2BIG` | -7 | yes | Argument list too long. |
| `ENOEXEC` | -8 | yes | Exec format error. |
| `EBADF` | -9 | yes | Bad file descriptor. |
| `ECHILD` | -10 | yes | No child processes. |
| `EAGAIN` | -11 | yes | Resource temporarily unavailable. |
| `ENOMEM` | -12 | yes | Cannot allocate memory. |
| `EACCES` | -13 | yes | Permission denied. |
| `EFAULT` | -14 | yes | Bad address. |
| `ENOTBLK` | -15 | no | Block device required. |
| `EBUSY` | -16 | yes | Device or resource busy. |
| `EEXIST` | -17 | yes | File exists. |
| `EXDEV` | -18 | no | Invalid cross-device link. |
| `ENODEV` | -19 | yes | No such device. |
| `ENOTDIR` | -20 | yes | Not a directory. |
| `EISDIR` | -21 | yes | Is a directory. |
| `EINVAL` | -22 | yes | Invalid argument. |
| `ENFILE` | -23 | no | Too many open files in system. |
| `EMFILE` | -24 | no | Too many open files. |
| `ENOTTY` | -25 | yes | Inappropriate ioctl for device. |
| `ETXTBSY` | -26 | yes | Text file busy. |
| `EFBIG` | -27 | no | File too large. |
| `ENOSPC` | -28 | yes | No space left on device. |
| `ESPIPE` | -29 | no | Illegal seek. |
| `EROFS` | -30 | no | Read-only file system. |
| `EMLINK` | -31 | no | Too many links. |
| `EPIPE` | -32 | yes | Broken pipe. |
| `EDOM` | -33 | no | Numerical argument out of domain. |
| `ERANGE` | -34 | yes | Numerical result out of range. |
| `EDEADLK` | -35 | no | Resource deadlock avoided. |
| `ENAMETOOLONG` | -36 | no | File name too long. |
| `ENOLCK` | -37 | no | No locks available. |
| `ENOSYS` | -38 | yes | Function not implemented. |
| `ENOTEMPTY` | -39 | yes | Directory not empty. |
| `ELOOP` | -40 | no | Too many levels of symbolic links. |
| `EWOULDBLOCK` | -11 | no | Alias of `EAGAIN`. |
| `EDEADLOCK` | -35 | no | Alias of `EDEADLK`. |

## The link ops of the file service

`OP_SYMLINK` and `OP_READLINK` (`abi/services.toml`) answer from this table. A caller held to a file root, or the kernel acting for one, makes and reads a link only with its path inside that root; outside it the answer is `EACCES`, and so it is for pid 0 acting for itself and for a caller whose root the kernel cannot answer. A link of a rooted maker is stamped with the root: a caller whose root is not that stamp reads or follows it `EACCES`. A place inside the root that the store does not allow (the root itself, a root outside `/tmp`, in or above a hidden tree), or a target that reads out of the root, is `EPERM`; a full link budget is `ENOSPC`. `OP_SETTIMES` asked not to follow sets the times of a link for a caller that may use it, and answers `EACCES` to any other, where Linux answers `EPERM` to a caller that does not own the link: the refusal is the one the store gives every use of a link it denies. The cases in full are on the [errors page](../../adr/0006-clang-lld-image-bound-links-errors.md) of ADR 0006.
