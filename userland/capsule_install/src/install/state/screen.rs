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

//! The screens, in the order a person meets them. Failed can follow
//! Writing or Verifying; Owner comes between a good install and Done, and
//! only when the TPM can be owned; nothing else is out of order.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Proofs,
    Disks,
    Confirm,
    Writing,
    Verifying,
    /// After a good install: take ownership of the TPM (tpm_owner).
    Owner,
    Done,
    Failed,
}

impl Screen {
    pub fn title(self) -> &'static str {
        match self {
            Screen::Welcome => "Install NØNOS on this computer",
            Screen::Proofs => "What this boot proved",
            Screen::Disks => "Choose the disk",
            Screen::Confirm => "Everything on this disk will be erased",
            Screen::Writing => "Writing",
            Screen::Verifying => "Reading back",
            Screen::Owner => "Protect the rollback floor",
            Screen::Done => "Installed",
            Screen::Failed => "Stopped",
        }
    }

    /// The title on the update row, said as an update, never an erase:
    /// `ready` when the data a new release opens is what is kept.
    pub fn kept_title(self, ready: bool) -> &'static str {
        match self {
            Screen::Confirm if ready => "Your data volume will be kept",
            Screen::Confirm => "Your data is not ready to keep",
            Screen::Done => "Updated",
            s => s.title(),
        }
    }

    /// The title when NØNOS is removed rather than installed.
    pub fn removal_title(self) -> &'static str {
        match self {
            Screen::Confirm => "Remove NØNOS from this disk",
            Screen::Done => "Removed",
            s => s.title(),
        }
    }

    /// One-based step for the header, of five that a person acts in.
    pub fn step(self) -> u8 {
        match self {
            Screen::Welcome | Screen::Proofs => 1,
            Screen::Disks => 2,
            Screen::Confirm => 3,
            Screen::Writing | Screen::Verifying | Screen::Failed => 4,
            Screen::Owner | Screen::Done => 5,
        }
    }
}
