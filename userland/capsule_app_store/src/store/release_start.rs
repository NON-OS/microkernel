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

//! Enter on an app published on another machine and imported here (ADR
//! 0003, unit 6). The Terminal holds its files and checks them against
//! the listing, and answers with the record of the release; the kernel
//! takes the enrol of its root from the store alone. The record is asked
//! only for the listing shown, vouched for here, whose release names the
//! measurement and whose developer key is the key the Terminal checked
//! under. Each kernel answer then says what follows.
//!
//! Pure; market_proofs holds it.

use alloc::vec::Vec;

use nonos_terminal_start::Enrol;

use super::listing::Listing;

const EAGAIN: i64 = -11;
const EACCES: i64 = -13;
const EBUSY: i64 = -16;
const EEXIST: i64 = -17;
const EPERM: i64 = -1;
const EINPROGRESS: i64 = -115;
const ESTALE: i64 = -116;

/// An enrol on the strip, its answer awaited.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Enrolling {
    pub ticket: u64,
    pub name: Vec<u8>,
}

/// What the person is told of an enrol.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnrolSaid {
    OnStrip,
    OtherRelease,
    RootsNotBack,
    Declined,
    Stale,
    Full,
    Ceiling,
    Refused(i64),
}

/// What follows a kernel answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Next {
    Wait(u64),
    Enrolled,
    Said(EnrolSaid),
}

/// Whether `e`, what the Terminal checked, is the release `l` shows.
pub fn bound(l: &Listing, e: &Enrol) -> bool {
    let k = &l.known;
    k.vouched
        && k.release.as_ref().is_some_and(|r| r.package == e.measurement())
        && k.detail.as_ref().is_some_and(|d| d.publisher_key == e.publisher)
}

fn said(rc: i64) -> EnrolSaid {
    match rc {
        EAGAIN => EnrolSaid::RootsNotBack,
        EACCES => EnrolSaid::Declined,
        ESTALE => EnrolSaid::Stale,
        EBUSY => EnrolSaid::Full,
        EPERM => EnrolSaid::Ceiling,
        e => EnrolSaid::Refused(e),
    }
}

/// After ASK_ENROL: a ticket to wait on; a root enrolled already, which
/// starts at once; or a refusal before anything was shown.
pub fn after_ask(rc: i64) -> Next {
    match rc {
        t if t >= 0 => Next::Wait(t as u64),
        EEXIST => Next::Enrolled,
        e => Next::Said(said(e)),
    }
}

/// After APPLY_ENROL of the ticket awaited.
pub fn after_apply(rc: i64, ticket: u64) -> Next {
    match rc {
        0 | 1 => Next::Enrolled,
        EINPROGRESS | EAGAIN => Next::Wait(ticket),
        e => Next::Said(said(e)),
    }
}

impl EnrolSaid {
    pub fn label(self) -> &'static [u8] {
        match self {
            EnrolSaid::OnStrip => b"answer the strip at the top to enrol it",
            EnrolSaid::OtherRelease => b"the files are of another release: nothing enrolled",
            EnrolSaid::RootsNotBack => b"the keyring is not ready: press Enter again soon",
            EnrolSaid::Declined => b"refused on the strip: nothing was enrolled",
            EnrolSaid::Stale => b"the strip was not answered: press Enter to ask again",
            EnrolSaid::Full => b"every release root is taken: remove one in Settings",
            EnrolSaid::Ceiling => b"it asks more than an app from elsewhere may hold",
            EnrolSaid::Refused(_) => b"the kernel refused the enrol: nothing was enrolled",
        }
    }
}
