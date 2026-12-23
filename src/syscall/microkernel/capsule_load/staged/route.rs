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
//! `MkCapsuleLoad` of a broker, the installer, staged in frames (ADR 0004,
//! checks page): the kernel answer to each step of `sequence.rs`. The image
//! goes into a run of frames of the stage books, never the heap, measured as
//! it is copied; the call is charged to the class and the account of the
//! parent it is attested for, never a pid; what it takes is in its entry from
//! the take, which `finish` gives back on every return; no heap across a yield.

use alloc::vec::Vec;

use super::super::errno::load_errno;
use super::super::request::CapsuleLoadRequest;
use super::super::stage::{self, Ticket};
use super::call::Call;
use super::over_run::Over;
use super::sequence::{Begun, Steps};
use super::{records, stage_in};
use crate::kernel_core::process_spawn::capsule_spawn::{staged_refusals, StagedRecords, StagedRun};
use crate::security::capsule_attest::Staging;
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL};

/// The records of a call: certificate, manifest, trailer, arguments.
pub(super) type Kept = [Vec<u8>; 4];

/// The pid of the child, or the errno of the step that refused.
pub(in super::super) fn run(req: &CapsuleLoadRequest) -> Result<i64, i64> {
    super::sequence::run(&mut Route { req, len: 0 })
}

struct Route<'q> {
    req: &'q CapsuleLoadRequest,
    /// The bytes of the image, read once at step 3.
    len: usize,
}

impl Steps for Route<'_> {
    type Call = Call;
    type Ticket = Ticket;
    type Records = Kept;
    /// None: step 11 clears again past the last yield (`over_run.rs`).
    type Cleared = ();
    type Staged = Staging;

    fn admit(&mut self) -> Result<Call, i64> {
        let (call, len) = super::call::admit(self.req)?;
        self.len = len;
        Ok(call)
    }

    fn take(&mut self, call: &Call) -> Result<Ticket, i64> {
        // The account of the parent is asked for at each admit (call.rs).
        stage::take(call, call.class, call.pages)
    }

    fn copy(&mut self) -> Result<Kept, i64> {
        records::copy(self.req)
    }

    fn refusals(&mut self, call: &Call, r: &Kept) -> Result<(), i64> {
        let [cert, manifest, trailer, args] = r;
        let records = StagedRecords { cert, manifest, trailer, args };
        let cleared = staged_refusals(&records, self.req.requested_caps, Some(call.parent));
        cleared.map(drop).map_err(load_errno)
    }

    fn keep(&mut self, t: &Ticket, r: Kept) -> Result<(), i64> {
        r.into_iter().try_for_each(|record| stage::keep_record(t, record))
    }

    fn pace(&mut self, t: &Ticket) -> Result<(), i64> {
        stage::pace(t)
    }

    fn claim(&mut self, t: &Ticket) -> Result<u64, i64> {
        stage::claim(t, self.req.on_behalf_of)
    }

    fn stage(&mut self, t: &mut Ticket) -> Result<Staging, i64> {
        let (len, ptr) = (self.len, self.req.elf_ptr);
        let staging = stage::with_run(t, |run| stage_in::stage(run.get_mut(..len)?, ptr).ok());
        staging.flatten().ok_or(ERRNO_FAULT)
    }

    fn back(&mut self, t: &Ticket) -> Result<Kept, i64> {
        match stage::records_back(t) {
            [Some(cert), Some(manifest), Some(trailer), Some(args)] => {
                Ok([cert, manifest, trailer, args])
            }
            _ => Err(ERRNO_INVAL),
        }
    }

    fn start(&mut self, t: &mut Ticket, at: u64, begun: Begun<Self>) -> Result<u32, i64> {
        let (req, len) = (self.req, self.len);
        let started = stage::with_run(t, |run| {
            let staged = StagedRun { start: at, len: u64::try_from(run.len()).ok()? };
            let mut over = Over::new(req, run.get(..len)?, staged, begun);
            let child = super::sequence::over_run(&mut over);
            Some((child, over.digest()))
        });
        let (child, digest) = started.flatten().ok_or(ERRNO_FAULT)?;
        let child = child?;
        stage::imprint(t, child, digest);
        Ok(child)
    }

    fn finish(&mut self, t: Ticket) {
        stage::finish(t);
    }
}
