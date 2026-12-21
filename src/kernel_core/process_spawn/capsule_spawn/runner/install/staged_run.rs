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

//! The quarantine asked again of the run a staged image lies in (ADR 0004,
//! alloc page, the free result, and condition 12 of the second review): the
//! claim refused frames a device may reach, and a hold set since, between
//! the measure and the start, means a device may have written the image
//! after its digest was taken. Asked after the map and before the child
//! first runs, a hold ends the child before its first instruction.

use core::fmt::Write;

use super::super::super::launch_trace::Phase;
use super::super::super::spec::SpawnError;
use super::params::InstallParams;
use crate::security::capsule_attest::MeasuredImage;

/// The run a staged image lies in: its first byte and its length in bytes.
#[derive(Clone, Copy)]
pub(crate) struct StagedRun {
    pub start: u64,
    pub len: u64,
}

/// The image is loaded; `ElfLoad` with an integrity line when a hold of the
/// quarantine meets the run of a staged start (a heap start has none).
pub(super) fn loaded(
    params: &InstallParams<'_>,
    image: &MeasuredImage<'_>,
) -> Result<(), SpawnError> {
    params.trace.mark(Phase::ImageLoaded);
    let Some(run) = params.staged else { return Ok(()) };
    if crate::memory::phys::quarantine::held_top(run.start, run.len).is_none() {
        return Ok(());
    }
    let mut line = crate::sys::serial::Line::new();
    let pages = run.len / crate::memory::phys::PAGE_SIZE_U64;
    let _ = write!(line, "[STAGE-INTEGRITY] run held before start pages={pages} measurement=");
    let _ = image.digest().iter().try_for_each(|b| write!(line, "{b:02x}"));
    line.end();
    Err(SpawnError::ElfLoad)
}
