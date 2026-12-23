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

//! Which account of the disk a stop gets, from how it stopped and how far it
//! had come; pure, for the host proofs.

use nonos_disk::{ToolsError, WriteError};

use super::failed_text::{
    KEPT, LOST, READBACK, RETRY_OTHER, RETRY_READBACK, RETRY_SWAPPED, RETRY_TABLE, RETRY_UPDATE,
    RETRY_UPDATE_READBACK, RETRY_UPDATE_TOOLS, STOPPED, SWAPPED, SWAPPED_BEFORE, UNTOUCHED,
    UPDATE_READBACK, UPDATE_STOPPED, UPDATE_TOOLS,
};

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

impl Stop {
    /// `by` is the error the writer stopped on, when it was the writer.
    pub fn of(by: Option<WriteError>) -> Stop {
        match by {
            Some(WriteError::TargetChanged) => Stop::Swapped,
            Some(WriteError::TargetKept) => Stop::Kept,
            Some(WriteError::Mismatch { .. } | WriteError::Tools(ToolsError::Mismatch { .. })) => {
                Stop::Lost
            }
            _ => Stop::Other,
        }
    }
}

/// What the disk holds now and what to do, by how the job stopped, whether
/// a write was sent, whether the table is complete, and what was updated.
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
    UpdateTools,
}

/// How far an update had come, for a disk that was updated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Update {
    No,
    /// It wrote toolchains and nothing else.
    AtTools,
    AtSystem,
}

pub fn advice(stop: Stop, sent: bool, table: bool, update: Update) -> Advice {
    match (stop, sent, table, update) {
        (Stop::Swapped, false, _, _) => Advice::SwappedBefore,
        (Stop::Swapped, true, _, _) => Advice::Swapped,
        (Stop::Kept, false, _, _) => Advice::Kept,
        (Stop::Lost | Stop::Other, false, _, _) => Advice::Untouched,
        (Stop::Kept | Stop::Lost | Stop::Other, true, _, Update::AtTools) => Advice::UpdateTools,
        (Stop::Lost, true, _, Update::No) => Advice::Lost,
        (Stop::Lost, true, _, Update::AtSystem) => Advice::UpdateReadback,
        (Stop::Kept | Stop::Other, true, true, Update::No) => Advice::Readback,
        (Stop::Kept | Stop::Other, true, false, Update::No) => Advice::Table,
        (Stop::Kept | Stop::Other, true, true, Update::AtSystem) => Advice::UpdateReadback,
        (Stop::Kept | Stop::Other, true, false, Update::AtSystem) => Advice::UpdateStopped,
    }
}

impl Advice {
    /// What is left of the disk, and what to do about it.
    pub fn said(self) -> (&'static str, &'static str) {
        match self {
            Advice::Swapped => (SWAPPED, RETRY_SWAPPED),
            Advice::SwappedBefore => (SWAPPED_BEFORE, RETRY_SWAPPED),
            Advice::Kept => (KEPT, RETRY_OTHER),
            Advice::Untouched => (UNTOUCHED, RETRY_OTHER),
            Advice::Lost => (LOST, RETRY_READBACK),
            Advice::Readback => (READBACK, RETRY_READBACK),
            Advice::Table => (STOPPED, RETRY_TABLE),
            Advice::UpdateReadback => (UPDATE_READBACK, RETRY_UPDATE_READBACK),
            Advice::UpdateStopped => (UPDATE_STOPPED, RETRY_UPDATE),
            Advice::UpdateTools => (UPDATE_TOOLS, RETRY_UPDATE_TOOLS),
        }
    }

    /// The disk chosen is no longer the one in place.
    pub fn gone(self) -> bool {
        matches!(self, Advice::Swapped | Advice::SwappedBefore)
    }
}
