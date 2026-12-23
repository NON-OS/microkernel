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

//! What each way an install, an update or a removal can stop left of the
//! disk, and what to do about it. Which of them a stop gets is
//! `failed_advice.rs`.

pub const RETRY_TABLE: &str = "Choose this disk again to start over, or another disk. Nothing else changed, and the drive you started from still boots.";
pub const RETRY_READBACK: &str =
    "Install onto this disk again. If the read-back fails twice, the disk is failing: use another.";
pub const RETRY_UPDATE: &str = "Choose this disk again and update it once more to finish. Until then your data volume stays as it was, and NØNOS does not start from this disk.";
pub const READBACK: &str =
    "It has a complete table, but its contents were not read back as written. Do not boot it.";
pub const STOPPED: &str =
    "The write stopped before the partition table was complete. Do not boot it.";
pub const REMOVAL_STOPPED: &str = "NØNOS may be removed from it in part. Do not boot it.";
pub const UPDATE_STOPPED: &str =
    "The update stopped before the new system was complete. Your data volume was not touched.";
pub const UPDATE_TOOLS: &str = "The update stopped at the toolchains, before it changed the system: this disk starts as it did before, perhaps without its toolchains. Your data volume was not touched.";
pub const RETRY_UPDATE_TOOLS: &str = "Choose this disk again and update it once more to finish. If it stops here again, the stick or the disk may be failing.";
pub const UPDATE_READBACK: &str = "Your data volume was not touched, but the new system was not read back as written. Do not boot it.";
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
