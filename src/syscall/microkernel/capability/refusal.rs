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
//! A refusal of the capability core as an errno: what the caller can act on.

use crate::capabilities::calls::Fail;
use crate::capabilities::core::ipc::IpcError;
use crate::capabilities::core::make::MakeError;
use crate::capabilities::core::waits::Refused;
use crate::capabilities::core::CapError;
use crate::syscall::microkernel::errnos::{
    ERRNO_AGAIN, ERRNO_ALREADY, ERRNO_BUSY, ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOENT, ERRNO_NOSPC, ERRNO_PERM, ERRNO_PIPE, ERRNO_SRCH,
    ERRNO_TIMEDOUT,
};

pub(super) fn cap(e: CapError) -> i64 {
    match e {
        CapError::NoCaller => ERRNO_SRCH,
        CapError::BadHandle => ERRNO_INVAL,
        CapError::Empty => ERRNO_NOENT,
        CapError::Occupied => ERRNO_BUSY,
        CapError::RightsGrow | CapError::AlreadyBadged | CapError::NotMintable | CapError::ClassDenied => ERRNO_PERM,
        CapError::ClockExhausted => ERRNO_AGAIN,
        CapError::IndexBroken => ERRNO_FAULT,
    }
}

fn ipc(e: IpcError) -> i64 {
    match e {
        IpcError::NoCaller => ERRNO_SRCH,
        IpcError::NotRunning => ERRNO_BUSY,
        IpcError::BadHandle | IpcError::NotEndpoint | IpcError::NotNotification | IpcError::NoLanding => ERRNO_INVAL,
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

/// Cancelled: no delivery will come (EPIPE). A wait with no time to wait
/// that found nothing is EAGAIN, one whose time ran out ETIMEDOUT.
pub(super) fn fail(e: Fail, polled: bool) -> i64 {
    match e {
        Fail::Refused(e) => refused(e),
        Fail::Cancelled => ERRNO_PIPE,
        Fail::TimedOut if polled => ERRNO_AGAIN,
        Fail::TimedOut => ERRNO_TIMEDOUT,
        Fail::Ended => ERRNO_SRCH,
    }
}
