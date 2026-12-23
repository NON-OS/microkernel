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

//! What to do after each way an install or an update can stop, and what
//! an update that stopped left of the disk; and which of them a stop
//! gets (`advice`), pure, for the host proofs.

pub const RETRY_TABLE: &str = "Choose this disk again to start over, or another disk. Nothing else changed, and the drive you started from still boots.";
pub const RETRY_READBACK: &str =
    "Install onto this disk again. If the read-back fails twice, the disk is failing: use another.";
pub const RETRY_UPDATE: &str = "Choose this disk again and update it once more to finish. Until then your data volume stays as it was, and NØNOS does not start from this disk.";
pub const UPDATE_STOPPED: &str =
    "The update stopped before the new system was complete. Your data volume was not touched.";
pub const UPDATE_READBACK: &str = "Your data volume was not touched, but the new system did not read back as written. Do not boot it.";
pub const RETRY_UPDATE_READBACK: &str =
    "Update this disk again. If the read-back fails twice, the disk is failing.";
pub const SWAPPED: &str = "The disk in place now is not the one chosen, or it does not keep what is written to it; the install stopped there. Do not boot either disk.";
pub const SWAPPED_BEFORE: &str =
    "The disk in place now is not the one chosen. Nothing was written to either.";
pub const RETRY_SWAPPED: &str = "Check which disk is connected, then choose it again from a fresh list. If it repeats with the same disk, the disk is failing: use another.";
pub const LOST: &str = "The disk did not keep a sector the install wrote to it. Do not boot it.";
pub const KEPT: &str = "Nothing was written: the disk chosen is the one this system runs from.";
pub const UNTOUCHED: &str = "Nothing was written to it: it holds what it held before.";
pub const RETRY_OTHER: &str =
    "Choose a disk again. If it repeats, photograph this screen and report it.";

/// How a job stopped, as the advice depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The disk under the install was no longer the one chosen.
    Swapped,
    /// The disk chosen is the one this system runs from.
    Kept,
    /// A sector the install wrote did not read back as written.
    Lost,
    Other,
}

/// What the disk holds now and what to do, by how the job stopped, whether
/// a write was sent, whether the table is complete, and whether it was an
/// update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Advice {
    Swapped,
    SwappedBefore,
    Kept,
    Untouched,
    Lost,
    Readback,
    Table,
    UpdateReadback,
    UpdateStopped,
}

pub fn advice(stop: Stop, sent: bool, table: bool, update: bool) -> Advice {
    match (stop, sent, table, update) {
        (Stop::Swapped, false, _, _) => Advice::SwappedBefore,
        (Stop::Swapped, true, _, _) => Advice::Swapped,
        (Stop::Kept, _, _, _) => Advice::Kept,
        (Stop::Lost | Stop::Other, false, _, _) => Advice::Untouched,
        (Stop::Lost, true, _, false) => Advice::Lost,
        (Stop::Lost, true, _, true) => Advice::UpdateReadback,
        (Stop::Other, true, true, false) => Advice::Readback,
        (Stop::Other, true, false, false) => Advice::Table,
        (Stop::Other, true, true, true) => Advice::UpdateReadback,
        (Stop::Other, true, false, true) => Advice::UpdateStopped,
    }
}
