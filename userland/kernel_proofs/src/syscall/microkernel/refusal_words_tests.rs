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

//! Every refusal of an object call has plain words a program can show
//! (nonos_libc refusal_words): each refusal of the core, mapped to its
//! errno as the kernel maps it (errno_of), and each outcome of a blocking
//! call, reads as something other than the bare "refused". The variant
//! lists are matched exhaustively, so a new refusal fails to build here
//! until it is listed.

#[path = "../../../../libc/src/caps/refusal_words.rs"]
mod words;

use super::errno_of::{cap, make, refused};
use super::errnos::*;
use crate::capabilities::core::ipc::IpcError;
use crate::capabilities::core::make::MakeError;
use crate::capabilities::core::waits::Refused;
use crate::capabilities::core::CapError;
use words::refusal_words;

const BARE: &str = "the call was refused";

fn every_cap() -> [CapError; 10] {
    use CapError::*;
    let _listed = |e: CapError| match e {
        NoCaller | BadHandle | Empty | Occupied | RightsGrow | AlreadyBadged | NotMintable
        | ClassDenied | ClockExhausted | IndexBroken => (),
    };
    [
        NoCaller,
        BadHandle,
        Empty,
        Occupied,
        RightsGrow,
        AlreadyBadged,
        NotMintable,
        ClassDenied,
        ClockExhausted,
        IndexBroken,
    ]
}

fn every_ipc() -> [IpcError; 11] {
    use IpcError::*;
    let _listed = |e: IpcError| match e {
        NoCaller | NotRunning | BadHandle | NotEndpoint | NotNotification | NoLanding | Empty
        | NoRight | OwesReply | NoReceiver | ClockExhausted => (),
    };
    [
        NoCaller,
        NotRunning,
        BadHandle,
        NotEndpoint,
        NotNotification,
        NoLanding,
        Empty,
        NoRight,
        OwesReply,
        NoReceiver,
        ClockExhausted,
    ]
}

#[test]
fn every_refusal_of_the_core_has_its_own_words() {
    let _listed = |e: MakeError| match e {
        MakeError::Cap(_) | MakeError::NotMade | MakeError::Full | MakeError::Quota => (),
    };
    let mut errnos: Vec<i64> = every_cap().iter().map(|&e| cap(e)).collect();
    errnos.extend(every_ipc().iter().map(|&e| refused(Refused::Ipc(e))));
    errnos.push(refused(Refused::Busy));
    errnos.extend([MakeError::NotMade, MakeError::Full, MakeError::Quota].map(make));
    for errno in errnos {
        assert_ne!(refusal_words(errno), BARE, "errno {errno} has no words");
    }
}

#[test]
fn every_outcome_of_a_blocking_call_has_its_own_words() {
    for errno in
        [ERRNO_PIPE, ERRNO_TIMEDOUT, ERRNO_AGAIN, ERRNO_SRCH, ERRNO_NOMEM, ERRNO_FAULT, ERRNO_INVAL]
    {
        assert_ne!(refusal_words(errno), BARE, "errno {errno} has no words");
    }
    assert_eq!(refusal_words(-9999), BARE, "an errno no call answers is the bare refusal");
}
