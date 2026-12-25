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

//! The errno each refusal of the capability core answers (errno_of): the
//! table the target calls publish, pinned variant by variant, so a change
//! to what a caller sees is a change to this test too.

use super::errno_of::{cap, make, refused, ERRNO_BADF};
use super::errnos::*;
use crate::capabilities::core::ipc::IpcError;
use crate::capabilities::core::make::MakeError;
use crate::capabilities::core::waits::Refused;
use crate::capabilities::core::CapError;

#[test]
fn each_capability_refusal_has_its_errno() {
    let table = [
        (CapError::NoCaller, ERRNO_SRCH),
        (CapError::BadHandle, ERRNO_BADF),
        (CapError::Empty, ERRNO_NOENT),
        (CapError::Occupied, ERRNO_BUSY),
        (CapError::RightsGrow, ERRNO_PERM),
        (CapError::AlreadyBadged, ERRNO_PERM),
        (CapError::NotMintable, ERRNO_PERM),
        (CapError::ClassDenied, ERRNO_PERM),
        (CapError::ClockExhausted, ERRNO_AGAIN),
        (CapError::IndexBroken, ERRNO_IO),
    ];
    for (e, errno) in table {
        assert_eq!(cap(e), errno, "{e:?}");
    }
}

#[test]
fn each_ipc_refusal_has_its_errno() {
    let table = [
        (IpcError::NoCaller, ERRNO_SRCH),
        (IpcError::NotRunning, ERRNO_BUSY),
        (IpcError::BadHandle, ERRNO_BADF),
        (IpcError::NotEndpoint, ERRNO_INVAL),
        (IpcError::NotNotification, ERRNO_INVAL),
        (IpcError::NoLanding, ERRNO_INVAL),
        (IpcError::Empty, ERRNO_NOENT),
        (IpcError::NoRight, ERRNO_PERM),
        (IpcError::OwesReply, ERRNO_ALREADY),
        (IpcError::NoReceiver, ERRNO_AGAIN),
        (IpcError::ClockExhausted, ERRNO_AGAIN),
    ];
    for (e, errno) in table {
        assert_eq!(refused(Refused::Ipc(e)), errno, "{e:?}");
    }
    assert_eq!(refused(Refused::Busy), ERRNO_BUSY);
    assert_eq!(refused(Refused::Cap(CapError::Empty)), ERRNO_NOENT);
}

#[test]
fn each_make_refusal_has_its_errno() {
    assert_eq!(make(MakeError::NotMade), ERRNO_INVAL);
    assert_eq!(make(MakeError::Full), ERRNO_NOSPC);
    assert_eq!(make(MakeError::Quota), ERRNO_AGAIN);
    assert_eq!(make(MakeError::Cap(CapError::ClassDenied)), ERRNO_PERM);
}
