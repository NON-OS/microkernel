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

//! A guest's clipboard selection giving way to the desktop's. Nothing tells
//! the bridge the desktop clipboard changed, so a guest that copied once
//! would keep pasting its own old text after the person copied something
//! else in another window. As the keyboard enters, the desktop clipboard's
//! generation is compared with the one this guest's copy made
//! (desk_copy.rs): when it has moved, the guest's selection ends and the
//! desktop's is offered. Pure, so the host proofs hold it.

use alloc::vec::Vec;

use super::state::Clip;
use super::which::Which;
use super::{Event, Objects};

/// Whether the desktop clipboard changed since this guest's copy made it
/// generation `copied`: `now` is its generation, None when it did not
/// answer, which takes nothing away; a guest that never copied out keeps
/// its selection.
pub fn desk_newer(copied: Option<u64>, now: Option<u64>) -> bool {
    match (copied, now) {
        (Some(ours), Some(now)) => now != ours,
        _ => false,
    }
}

/// End the guest's selection and let the desktop's be offered.
pub fn give_way(objects: &Objects, clip: &mut Clip, out: &mut Vec<u8>) {
    let which = Which::Data;
    clip.copied = None;
    let Some(old) = clip.held[which.at()].take() else { return };
    if objects.get(old) == Some(which.source()) {
        Event::new(old, which.source_events().1).send(out);
    }
}
