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
//! The errno of a blocking call that did not complete: a refusal of the
//! core (errno_of), or a cancel, a timeout or the end of the caller.

pub(super) use super::errno_of::make;
use super::errno_of::refused;
use crate::capabilities::calls::Fail;
use crate::syscall::microkernel::errnos::{
    ERRNO_AGAIN, ERRNO_NOMEM, ERRNO_PIPE, ERRNO_SRCH, ERRNO_TIMEDOUT,
};

/// Cancelled: no delivery will come (EPIPE). A wait with no time to wait
/// that found nothing is EAGAIN, one whose time ran out ETIMEDOUT.
pub(super) fn fail(e: Fail, polled: bool) -> i64 {
    match e {
        Fail::Refused(e) => refused(e),
        Fail::Cancelled => ERRNO_PIPE,
        Fail::TimedOut if polled => ERRNO_AGAIN,
        Fail::TimedOut => ERRNO_TIMEDOUT,
        Fail::Ended => ERRNO_SRCH,
        Fail::NoMemory => ERRNO_NOMEM,
    }
}
