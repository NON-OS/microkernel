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

//! The errno each refusal of the capability core answers: part of the
//! published behaviour of the target calls, so a caller can act on it.
//! Apart from `refusal`, which adds the outcomes of a blocking call, so
//! the host tests can pin every mapping without the kernel side.

use crate::capabilities::core::ipc::IpcError;
use crate::capabilities::core::make::MakeError;
use crate::capabilities::core::waits::Refused;
use crate::capabilities::core::CapError;
use crate::syscall::microkernel::errnos::{
    ERRNO_AGAIN, ERRNO_ALREADY, ERRNO_BUSY, ERRNO_INVAL, ERRNO_IO, ERRNO_NOENT, ERRNO_NOSPC,
    ERRNO_PERM, ERRNO_SRCH,
};

/// EBADF, the Linux value: a handle past the end of the table of the
/// caller, or one that names no slot. The capability calls alone answer
/// it, so it is kept beside their map rather than in errnos.rs, which the
/// extracted modules read.
pub(super) const ERRNO_BADF: i64 = -9;

pub(super) fn cap(e: CapError) -> i64 {
    match e {
        CapError::NoCaller => ERRNO_SRCH,
        CapError::BadHandle => ERRNO_BADF,
        CapError::Empty => ERRNO_NOENT,
        CapError::Occupied => ERRNO_BUSY,
        CapError::RightsGrow
        | CapError::AlreadyBadged
        | CapError::NotMintable
        | CapError::ClassDenied => ERRNO_PERM,
        CapError::ClockExhausted => ERRNO_AGAIN,
        CapError::IndexBroken => ERRNO_IO,
    }
}

fn ipc(e: IpcError) -> i64 {
    match e {
        IpcError::NoCaller => ERRNO_SRCH,
        IpcError::NotRunning => ERRNO_BUSY,
        IpcError::BadHandle => ERRNO_BADF,
        IpcError::NotEndpoint | IpcError::NotNotification | IpcError::NoLanding => ERRNO_INVAL,
        IpcError::Empty => ERRNO_NOENT,
        IpcError::NoRight => ERRNO_PERM,
        IpcError::OwesReply => ERRNO_ALREADY,
        IpcError::NoReceiver | IpcError::ClockExhausted => ERRNO_AGAIN,
    }
}

/// Busy: the thread is inside another call.
pub(super) fn refused(e: Refused) -> i64 {
    match e {
        Refused::Cap(e) => cap(e),
        Refused::Ipc(e) => ipc(e),
        Refused::Busy => ERRNO_BUSY,
    }
}

pub(super) fn make(e: MakeError) -> i64 {
    match e {
        MakeError::Cap(e) => cap(e),
        MakeError::NotMade => ERRNO_INVAL,
        MakeError::Full => ERRNO_NOSPC,
        MakeError::Quota => ERRNO_AGAIN,
    }
}
