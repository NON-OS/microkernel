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

//! The pass the toolchain list asks for (src/fs/toolchains/keep.rs) when no
//! disk is kept: it keeps the disk whose table holds the partition the
//! loader named, and nothing else. A boot that writes no store must not
//! keep a disk the loader did not come from, so another NONOS disk is
//! never kept here and a refused row ends the pass; that choice stays with
//! a store write (select.rs). A pass that keeps nothing starts no wait and
//! says no end: those belong to the passes of select.rs alone.

use super::backend::Backend;
use super::boot_rule::asks;
use super::booted::{from_usb, partition};
use super::found::Found;
use super::identify::identify;
use super::kept::{chosen, keep};
use super::kind::Kind;
use super::order::order;
use super::said::say;
use super::seen_line::line;

/// The kept disk, or the boot disk kept now; None when the loader named
/// no partition, a row was refused, or no row holds it.
pub fn boot_disk() -> Option<Backend> {
    if let Some(b) = chosen() {
        return Some(b);
    }
    let boot = partition()?;
    let usb = from_usb();
    for backend in order() {
        let usb_row = backend.kind() == Kind::UsbMsc;
        if !asks(usb_row, usb) || super::data_drive::is_data_drive(backend) {
            continue;
        }
        let (found, seen) = identify(backend, Some(&boot));
        say(backend, &line(backend, &seen));
        match found {
            Found::Layout { places, tools, boot: true } => {
                return Some(keep(backend, places, tools))
            }
            Found::Layout { .. } | Found::Absent => {}
            Found::Refused(_) => return None,
        }
    }
    None
}
