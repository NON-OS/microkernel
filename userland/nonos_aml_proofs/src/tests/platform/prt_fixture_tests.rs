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

//! The routing table of the acpi-loop boot row's unread SSDT
//! (capsule_acpi/test/firmware_unread_ssdt.py) read as the ACPI service
//! reads it: the first entry kept, the second refused for its pin alone.

use super::run::evaluator;
use crate::consts::{at, Consts};
use crate::load::Aml;
use crate::platform::{inventory, routes, PrtRefused, PrtWhy};
use crate::probe::Probe;

const SSDT: &[u8] = include_bytes!("../../../../capsule_acpi/test/unread.aml");

#[test]
fn the_fixture_keeps_one_route_and_refuses_the_other_for_its_pin() {
    let (mut aml, mut exec) = (Aml::default(), Consts::default());
    // QEMU's own DSDT comes first; an empty one stands for it here.
    aml.load_table(crate::enc::table(b"DSDT", 2, &[]), &mut exec).expect("a DSDT loads");
    aml.load_table(SSDT.to_vec(), &mut exec).expect("the fixture loads");
    let dev = at(&aml, "\\_SB.PRT9").expect("its device");
    let mut probe = Probe::default();
    let (devices, _) = inventory(&mut aml, &mut evaluator(&mut probe));
    assert!(devices.iter().any(|d| d.id == dev), "the service reaches it by its inventory");
    let r = routes(&mut aml, &mut evaluator(&mut probe), dev).expect("a _PRT").expect("it reads");
    assert_eq!(r.routes.len(), 1);
    let kept = &r.routes[0];
    assert_eq!((kept.slot, kept.pin, kept.gsi), (0, 0, Some(16)));
    assert_eq!(r.refused, [PrtRefused::Entry(1, PrtWhy::NoSuchPin)]);
}
