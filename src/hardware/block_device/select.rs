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

//! Which disk the block layer reads and writes: the one NONOS lives on.
//!
//! A machine may carry the boot disk of the firmware on AHCI next to the data disk
//! on NVMe, or the stick of an installer next to the disk it installed, so each
//! backend is asked in turn whether its disk carries the store header or the
//! disk plan. The one whose table holds the partition of the loader is kept, with
//! none named the first, and another only as settle.rs allows. Nothing is kept
//! while a driver is still starting or a caller lacks the rights to ask.

use super::backend::Backend;
use super::booted;
use super::found::Found;
use super::gave_up::gave_up;
use super::identify::identify;
use super::kept::{chosen, keep};
use super::order::order;
use super::pass::Pass;
use super::refusal::of_caller;
use super::said::say;
use super::seen_line::line;
use super::settle::settle;
use super::wait::refused_now;
use super::wire::endpoint_of;
use super::BlockDeviceError;

pub fn selected() -> Result<Backend, BlockDeviceError> {
    if let Some(b) = chosen() {
        return Ok(b);
    }
    let boot = booted::partition();
    let (mut other, mut refused, mut pass) = (None, None, Pass::default());
    for backend in order() {
        // A data drive is never the NONOS disk, whatever its sectors hold.
        if pass.skips(endpoint_of(&backend)) || super::data_drive::is_data_drive(backend) {
            continue;
        }
        let (found, seen) = identify(backend, boot.as_ref());
        say(backend, &line(backend, &seen));
        match found {
            Found::Layout { places, tools, boot: true } => return Ok(keep(backend, places, tools)),
            Found::Layout { places, tools, .. } if boot.is_none() => {
                return Ok(keep(backend, places, tools))
            }
            Found::Layout { places, tools, .. } => {
                other.get_or_insert((backend, places, tools));
            }
            Found::Absent => {}
            /*
             * A backend that could not be asked is not passed over: the disk
             * behind it may be the right one, and settling on another now
             * would split reads and writes across two disks.
             */
            Found::Refused(e) => {
                if !of_caller(e) {
                    refused_now();
                }
                if other.is_none() {
                    gave_up(backend, e);
                    return Err(e);
                }
                pass.refused(endpoint_of(&backend), e);
                refused = Some(e);
            }
        }
    }
    settle(other, refused)
}
