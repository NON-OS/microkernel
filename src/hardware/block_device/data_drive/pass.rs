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

//! The pass that finds data drives: every backend but the NONOS disk is
//! asked for a header, those whose serial names a role first (serial.rs),
//! and a drive is kept only once its header verifies.

use alloc::boxed::Box;
use core::sync::atomic::Ordering;

use super::super::backend::Backend;
use super::super::capacity::capacity_on;
use super::super::read::read_on;
use super::header_rule::{shape, Refused, HEADER_BYTES};
use super::rule::Offer;
use super::serial::by_serial;
use super::{verify, CHECKED_MS, DRIVES, HEADERS};

/// Ask every backend but the NONOS disk for a header, and keep each drive
/// whose header verifies. One that does not is said and passed over, and
/// counts for no role.
pub(super) fn pass() {
    let nonos = super::super::kept::chosen();
    let mut block = Box::new([0u8; HEADER_BYTES]);
    for b in by_serial() {
        if Some(b) == nonos || read_on(b, 0, &mut block[..]).is_err() {
            continue;
        }
        // Signed first, then held to the floor of the role (floor.rs, H-55).
        let role = match shape(&block, 0) {
            Ok((role, serial)) if verify::signed_by_anchor(&block) => {
                let Some(floor) = super::floor::floor(role) else {
                    continue;
                };
                if serial < floor {
                    refused(b, Refused::Rollback);
                    continue;
                }
                role
            }
            Ok(_) => {
                refused(b, Refused::Signature);
                continue;
            }
            Err(Refused::NotADrive) => continue,
            Err(why) => {
                refused(b, why);
                continue;
            }
        };
        let Ok(sectors) = capacity_on(b) else { continue };
        let offer = DRIVES.lock().offer(role, b, sectors, nonos);
        match offer {
            Offer::Kept => {
                HEADERS.lock()[usize::from(role) - 1] = Some(block.clone());
                super::generation::bump(role);
                CHECKED_MS[usize::from(role) - 1]
                    .store(crate::time::timestamp_millis(), Ordering::Release);
                // On serial as well as in the RAM log: info lines reach no
                // serial, and a boot report asks which drives were taken.
                let line = alloc::format!(
                    "[DRIVE] role {} on {}: {} sectors, read-only, header verified",
                    role,
                    b.shown(),
                    sectors
                );
                crate::log::info!("{line}");
                crate::sys::serial::println(line.as_bytes());
            }
            Offer::Duplicate => crate::log::warn!(
                "[DRIVE] role {} on {} refused: the role has a drive",
                role,
                b.shown()
            ),
            Offer::Again | Offer::NonosDisk => {}
        }
    }
}

fn refused(b: Backend, why: Refused) {
    let line =
        alloc::format!("[DRIVE] {} passed over: its header is refused ({:?})", b.shown(), why);
    crate::log::warn!("{line}");
    crate::sys::serial::println(line.as_bytes());
}
