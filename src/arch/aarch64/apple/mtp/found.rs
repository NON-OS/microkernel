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

//! Said of MTP at boot, before the driver writes anything: where the device
//! tree was refused, and what each stream of its DART does as it was handed
//! over. No address is said. The first attach resets that DART, and whether
//! the firmware of MTP is reached through it is then no longer to be seen.

use super::super::mtp_streams::shown;
use super::described::{described, refused_at};
use crate::arch::aarch64::iommu::dart::backend;
use crate::arch::aarch64::iommu::dart::regs::PROTECT_TTBR_TCR;
use crate::arch::aarch64::iommu::dart::was::Was;
use crate::sys::serial::Line;

/// Of a tree that was refused; no DART is needed to say it.
pub fn say_refused() {
    if let Some(at) = refused_at() {
        let mut l = Line::new();
        l.str(b"[MTP] the device tree is refused at ").str(at.words().as_bytes()).end();
    }
}

pub fn say_found() {
    let Some(Ok(Some(mtp))) = described() else { return };
    let Some(left) = backend::look(mtp.dart) else {
        let locked = backend::was_left(mtp.dart, mtp.stream) == Some(Was::Locked);
        let why: &[u8] = if locked { b": firmware locked it" } else { b"" };
        return Line::new().str(b"[MTP] its DART is not in service").str(why).end();
    };
    let mut l = Line::new();
    l.str(b"[MTP] dart as found: ").dec(u64::from(left.streams));
    l.str(b" streams, PROTECT ").hex(u64::from(left.protect));
    l.str(if left.protect & PROTECT_TTBR_TCR == 0 { b" (not locked)" } else { b" (locked)" });
    l.str(b"; each that is on or has a table, and that of MTP:").end();
    for h in shown(&left, mtp.stream) {
        let mut l = Line::new();
        l.str(b"[MTP]  stream ").dec(u64::from(h.stream)).str(b" TCR ").hex(u64::from(h.tcr));
        l.str(if h.ttbr.is_some() { b", a table set" } else { b", no table" }).end();
    }
    if left.more > 0 {
        Line::new().str(b"[MTP]  and ").dec(u64::from(left.more)).str(b" streams more").end();
    }
}
