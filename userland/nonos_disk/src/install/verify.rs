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

//! The read-back of an install, through its target. No write is checked
//! there, so a disk swapped in after the last write is found when a sector
//! reads back different: the witness says which disk answered, and the
//! advice of the installers follows it.

use super::run::Install;
use super::target::InstallTarget;
use crate::session::Verifier;
use crate::writer::WriteError;

impl<'a, T: InstallTarget> Install<'a, T> {
    /// One step of `verifier` over the disk. A step that fails on a disk
    /// that reads differently where the install wrote is `TargetChanged`,
    /// which the install then answers for good.
    pub fn verify_step(
        &mut self,
        verifier: &mut Verifier<'_>,
        budget: usize,
    ) -> Result<bool, WriteError> {
        if let Some(e) = self.failed {
            return Err(e);
        }
        let stepped = verifier.step(self.target.sink(), budget);
        if stepped.is_err() {
            self.witness.recheck(self.target.sink());
            if self.witness.changed {
                self.failed = Some(WriteError::TargetChanged);
                return Err(WriteError::TargetChanged);
            }
        }
        stepped
    }
}
