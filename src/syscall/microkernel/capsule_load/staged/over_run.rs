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
//! Steps 10 to 12 of a staged load over the run its image lies in (ADR
//! 0004, checks page): the image made from the run and the digest of step 9,
//! the parent attested again with the checks of rule 4 and its class read
//! again (C2 of the fourth review), then the trust checks and the start.

use super::super::errno::load_errno;
use super::super::parent;
use super::super::request::CapsuleLoadRequest;
use super::call::Call;
use super::class::class_of;
use super::route::Kept;
use super::sequence::OverRun;
use crate::kernel_core::process_spawn::capsule_spawn::{
    staged_refusals, staged_start, AttestedParent, StagedRecords, StagedRun,
};
use crate::security::capsule_attest::{MeasuredImage, Staging};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_PERM};

/// The kernel answers to steps 10 to 12 of one staged load.
pub(super) struct Over<'r> {
    req: &'r CapsuleLoadRequest,
    run: &'r [u8],
    staged: StagedRun,
    call: Call,
    records: Kept,
    staging: Option<Staging>,
    image: Option<MeasuredImage<'r>>,
    digest: [u8; 32],
}

impl<'r> Over<'r> {
    pub(super) fn new(
        req: &'r CapsuleLoadRequest,
        run: &'r [u8],
        staged: StagedRun,
        (call, records, (), staging): (Call, Kept, (), Staging),
    ) -> Self {
        let staging = Some(staging);
        Over { req, run, staged, call, records, staging, image: None, digest: [0; 32] }
    }

    /// The digest of the image once measured, which a quarantine line names.
    pub(super) fn digest(&self) -> [u8; 32] {
        self.digest
    }
}

impl OverRun for Over<'_> {
    type Parent = Option<AttestedParent>;

    fn image(&mut self) -> Result<(), i64> {
        let staging = self.staging.take().ok_or(ERRNO_FAULT)?;
        let image = MeasuredImage::staged(self.run, staging).ok_or(ERRNO_FAULT)?;
        self.digest = *image.digest();
        self.image = Some(image);
        Ok(())
    }

    fn attest_again(&mut self) -> Result<Option<AttestedParent>, i64> {
        let parent = parent::after_copies(self.req.on_behalf_of, Some(self.call.parent))?;
        let caps = parent.and_then(|p| crate::process::caps::bits(p.pid())).ok_or(ERRNO_PERM)?;
        if class_of(caps) != self.call.class {
            return Err(ERRNO_PERM);
        }
        Ok(parent)
    }

    fn spawn(&mut self, parent: Self::Parent) -> Result<u32, i64> {
        let [cert, manifest, trailer, args] = &self.records;
        let records = StagedRecords { cert, manifest, trailer, args };
        let image = self.image.as_ref().ok_or(ERRNO_FAULT)?;
        // The values step 6 cleared, built again past the last yield.
        let cleared = staged_refusals(&records, self.req.requested_caps, parent);
        let cleared = cleared.map_err(load_errno)?;
        let asked = (self.req.requested_caps, parent);
        staged_start(&records, image, asked, self.staged, cleared).map_err(load_errno)
    }
}
