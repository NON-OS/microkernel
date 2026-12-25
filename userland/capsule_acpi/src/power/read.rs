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

//! Reading the batteries and adapters through their methods: _STA for the
//! battery-present bit (ACPI 6.5, 6.3.7), _BIX or else _BIF, _BST, _PSR.
//! Through the caller's evaluator, so `nonos_aml_proofs` mounts this file
//! and runs it against a modelled laptop.

use super::state::{Battery, Power};
use alloc::vec::Vec;
use nonos_aml::exec::Fault;
use nonos_aml::load::Aml;
use nonos_aml::namespace::Id;
use nonos_aml::object::Object;
use nonos_aml::platform::{child, sta, DeviceInfo, Eval, BATTERY};
use nonos_aml::power::{online, parse_bif, parse_bix, parse_bst};

fn call(aml: &mut Aml, eval: &mut Eval<'_>, dev: Id, seg: [u8; 4]) -> Option<Object> {
    child(aml, eval, dev, seg, Vec::new())?.ok()
}

/// Every PNP0C0A battery and ACPI0003 adapter in the inventory.
pub fn find(devices: &[DeviceInfo]) -> Power {
    let is = |d: &DeviceInfo, id: &[u8]| {
        d.hid.as_ref().is_some_and(|h| h.is(id)) || d.cids.iter().any(|c| c.is(id))
    };
    let batteries = devices.iter().filter(|d| is(d, b"PNP0C0A")).map(|d| Battery {
        id: d.id,
        present: false,
        unread: false,
        info: None,
        status: None,
        told: 0,
        unread_said: 0,
    });
    let adapters = devices.iter().filter(|d| is(d, b"ACPI0003")).map(|d| (d.id, None));
    Power { batteries: batteries.collect(), adapters: adapters.collect(), ..Power::default() }
}

/// A faulting _STA leaves what was last read and marks the battery unread:
/// an EC that did not answer this once says nothing about the battery.
/// _STA as it answered is returned, for the bring-up trace.
pub fn read_info(b: &mut Battery, aml: &mut Aml, eval: &mut Eval<'_>) -> Result<u64, Fault> {
    let s = read_presence(b, aml, eval)?;
    if b.present {
        read_bix(b, aml, eval);
    }
    Ok(s)
}

/// _STA alone: a battery found absent forgets what it last said, so no
/// charge of one taken out is ever reported again.
fn read_presence(b: &mut Battery, aml: &mut Aml, eval: &mut Eval<'_>) -> Result<u64, Fault> {
    let s = match sta(aml, eval, b.id) {
        Ok(s) => s,
        Err(f) => {
            b.unread = true;
            return Err(f);
        }
    };
    (b.unread, b.present) = (false, s & BATTERY != 0);
    if !b.present {
        (b.info, b.status) = (None, None);
    }
    Ok(s)
}

fn read_bix(b: &mut Battery, aml: &mut Aml, eval: &mut Eval<'_>) {
    let bix = call(aml, eval, b.id, *b"_BIX").and_then(|v| parse_bix(&v));
    b.info = bix.or_else(|| call(aml, eval, b.id, *b"_BIF").and_then(|v| parse_bif(&v)));
}

/// After a Notify on the battery, whatever its value: _STA again, since
/// firmware that says an insertion or a removal with 0x80 alone, or with a
/// bus or device check (0x00, 0x01), is common; and the information on
/// 0x81, on a battery just put in, or when none was read. True when the
/// information was read.
pub fn read_notified(
    b: &mut Battery,
    aml: &mut Aml,
    eval: &mut Eval<'_>,
    value: u8,
) -> (Result<u64, Fault>, bool) {
    let was = b.present;
    let s = read_presence(b, aml, eval);
    let info = s.is_ok() && b.present && (value == 0x81 || !was || b.info.is_none());
    if info {
        read_bix(b, aml, eval);
    }
    (s, info)
}

pub fn read_status(b: &mut Battery, aml: &mut Aml, eval: &mut Eval<'_>) {
    if b.present {
        b.status = call(aml, eval, b.id, *b"_BST").and_then(|v| parse_bst(&v));
    }
}

pub fn read_adapter(ac: &mut (Id, Option<bool>), aml: &mut Aml, eval: &mut Eval<'_>) {
    ac.1 = call(aml, eval, ac.0, *b"_PSR").and_then(|v| online(&v));
}

/// After a Notify to the battery or adapter `notified`: every other present
/// battery's state and every adapter, read again. Firmware tells of the
/// charger going in or out on the adapter, on the battery, or on both, and
/// the bar shows the charger and the charging together, so neither waits for
/// the minute's reading. The notified battery itself was read already.
pub fn read_moved(p: &mut Power, notified: Id, aml: &mut Aml, eval: &mut Eval<'_>) {
    for b in p.batteries.iter_mut().filter(|b| b.id != notified && b.present) {
        read_status(b, aml, eval);
    }
    for a in p.adapters.iter_mut() {
        read_adapter(a, aml, eval);
    }
}
