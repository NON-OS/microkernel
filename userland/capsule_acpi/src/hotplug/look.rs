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

//! A bus check, device check or device check light (ACPI 6.5, 5.6.6):
//! each device it covers, parents first, is there or gone by its `_STA`.
//! Below a device that is gone nothing is asked: it went with its parent,
//! whatever its own `_STA` would say. A dock found present is docked with
//! `_DCK(1)` before anything below it is looked at. A check is held to
//! `CHECK_LIMIT_MS` as a whole (`nonos_aml::hotplug::bounded`): past it,
//! the devices not yet looked at are left as they were, and it says so.

use super::arrive::arrive;
use super::check_words::{seconds, CUT, CUT_END};
use super::dock::{docked, undocked};
use super::leave::leave;
use crate::boot::{evaluator, path, Acpi};
use crate::sys::clock::now_ms;
use crate::sys::log::Line;
use alloc::vec::Vec;
use nonos_aml::hotplug::{bounded, is_dock, present, targets, Looked};
use nonos_aml::load::Aml;
use nonos_aml::namespace::Id;

fn under(aml: &Aml, mut t: Id, a: Id) -> bool {
    for _ in 0..64 {
        let Some(p) = aml.ns.get(t).map(|e| e.parent).filter(|p| *p != t) else { return false };
        if p == a {
            return true;
        }
        t = p;
    }
    false
}

pub fn look(acpi: &mut Acpi, id: Id, deep: bool) {
    if is_dock(&acpi.aml, id) {
        let here = present(&mut acpi.aml, &mut evaluator(&mut acpi.host), id);
        match here {
            Some(true) if !docked(acpi, id) => return,
            Some(false) => undocked(acpi, id),
            _ => {}
        }
    }
    let mut gone: Vec<Id> = Vec::new();
    let covered = targets(&acpi.aml, id, deep);
    let looked = bounded(&covered, &mut now_ms, &mut |t| {
        let here = match gone.iter().any(|g| under(&acpi.aml, t, *g)) {
            true => Some(false),
            false => present(&mut acpi.aml, &mut evaluator(&mut acpi.host), t),
        };
        match here {
            Some(true) => arrive(acpi, t),
            Some(false) => {
                gone.push(t);
                leave(acpi, t);
            }
            None => {}
        }
    });
    if looked.cut() {
        say_cut(acpi, id, looked);
    }
}

fn say_cut(acpi: &Acpi, id: Id, l: Looked) {
    let at = path(&acpi.aml, id);
    Line::new(b"hotplug ")
        .str(at.as_bytes())
        .str(b": check stopped at ")
        .dec(l.looked as u64)
        .str(b" of ")
        .dec(l.of as u64)
        .str(b" after ")
        .dec(l.ms)
        .str(b" ms")
        .end();
    Line::new(CUT[0])
        .str(at.as_bytes())
        .str(CUT[1])
        .dec(seconds(l.ms))
        .str(CUT[2])
        .dec(l.looked as u64)
        .str(CUT[3])
        .dec(l.of as u64)
        .str(CUT_END)
        .end();
}
