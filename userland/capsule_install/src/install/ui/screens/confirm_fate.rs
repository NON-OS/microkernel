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

//! What the disk holds, and what the lit choice does to that. A disk whose
//! first sectors are empty may still hold data: Btrfs, mdadm and bcache on a
//! whole disk start past what is read here.

use alloc::format;
use alloc::string::String;

use nonos_blk_client::{Contents, Disk};
use nonos_disk::Keep;

use crate::install::state::State;
use crate::install::ui::disk::Fate;

pub fn fate(state: &State, d: &Disk) -> Fate {
    let holds = match (d.contents, state.keep) {
        (_, Some(Keep::No(why))) => format!("It holds {}.", why.text()),
        (Contents::Nonos, _) => String::from("It holds NØNOS."),
        (Contents::OtherGpt | Contents::Mbr, _) => String::from("It holds another system."),
        (Contents::Unknown, _) => String::from("It holds data this installer cannot identify."),
        (Contents::Unread(_), _) => String::from("It did not say what it holds."),
        (Contents::Blank, _) => String::from("Its first sectors are empty."),
    };
    let (then, lost) = if state.on_update_row() && !state.keep_ready() {
        ("Your data on it is not ready to be kept.", false)
    } else if !state.ready() {
        ("Nothing on it will be changed.", false)
    } else if state.removing() {
        ("Nothing will open its data volume again.", true)
    } else if state.updating() {
        ("Your data volume and its key are kept.", false)
    } else {
        ("Everything on it will be erased for good.", true)
    };
    Fate { says: format!("{holds} {then}"), lost }
}
