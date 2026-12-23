// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

// The ErrorKind of a raw OS error, as the unix std of Linux decodes it
// (library/std/src/sys/io/error/unix.rs): the same errno, the same kind,
// and Uncategorized for the rest.

use crate::io::ErrorKind::{self, *};
use crate::sys::pal::errno::*;

pub fn decode_error_kind(code: i32) -> ErrorKind {
    match code {
        E2BIG => ArgumentListTooLong,
        EADDRINUSE => AddrInUse,
        EADDRNOTAVAIL => AddrNotAvailable,
        EBUSY => ResourceBusy,
        ECONNABORTED => ConnectionAborted,
        ECONNREFUSED => ConnectionRefused,
        ECONNRESET => ConnectionReset,
        EDEADLK => Deadlock,
        EDQUOT => QuotaExceeded,
        EEXIST => AlreadyExists,
        EFBIG => FileTooLarge,
        EHOSTUNREACH => HostUnreachable,
        EINTR => Interrupted,
        EINVAL => InvalidInput,
        EISDIR => IsADirectory,
        ELOOP => FilesystemLoop,
        ENOENT => NotFound,
        ENOMEM => OutOfMemory,
        ENOSPC => StorageFull,
        ENOSYS | EOPNOTSUPP => Unsupported,
        EMLINK => TooManyLinks,
        ENAMETOOLONG => InvalidFilename,
        ENETDOWN => NetworkDown,
        ENETUNREACH => NetworkUnreachable,
        ENOTCONN => NotConnected,
        ENOTDIR => NotADirectory,
        ENOTEMPTY => DirectoryNotEmpty,
        EPIPE => BrokenPipe,
        EROFS => ReadOnlyFilesystem,
        ESPIPE => NotSeekable,
        ESTALE => StaleNetworkFileHandle,
        ETIMEDOUT => TimedOut,
        ETXTBSY => ExecutableFileBusy,
        EXDEV => CrossesDevices,
        EINPROGRESS => InProgress,
        EACCES | EPERM => PermissionDenied,
        EAGAIN => WouldBlock,
        _ => Uncategorized,
    }
}

pub fn is_interrupted(code: i32) -> bool {
    code == EINTR
}
