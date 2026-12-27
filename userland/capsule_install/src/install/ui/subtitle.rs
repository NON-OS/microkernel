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

//! The line under the title of each screen: what the screen is for.

use super::proofs_subtitle::proofs_subtitle;
use crate::install::state::{Screen, State};

pub fn subtitle(state: &State) -> &'static str {
    let boot = &state.boot;
    match state.screen {
        Screen::Welcome if !state.read => "Reading this boot.",
        Screen::Welcome if state.image.is_none() => "This boot cannot install NØNOS.",
        Screen::Welcome => "Puts the system you are running on a disk here.",
        Screen::Proofs => proofs_subtitle(boot.available, boot.proof, boot.path_only),
        Screen::Disks if state.disks.is_empty() => "There is no disk to install to.",
        Screen::Disks => "Which disk should NØNOS go on?",
        Screen::Confirm if !state.ready() => "Nothing will be written to this disk.",
        Screen::Confirm => "Nothing is written until you type the word.",
        Screen::Writing => "Writing NØNOS to the disk. Keep the computer on.",
        Screen::Verifying => "Comparing the disk with what was written to it.",
        Screen::Owner => "One question before the restart.",
        Screen::Done if state.removing() => "This disk no longer starts NØNOS.",
        Screen::Done => "Every sector read back as it was written.",
        Screen::Failed if state.removing() => "The removal stopped.",
        Screen::Failed if state.updating() => "The update stopped.",
        Screen::Failed => "The install stopped.",
    }
}
