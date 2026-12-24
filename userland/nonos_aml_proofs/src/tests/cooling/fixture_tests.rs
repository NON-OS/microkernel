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

//! The SSDT of the thermal-passive boot row
//! (capsule_acpi/test/thermal_passive_ssdt.py) read as the ACPI service
//! reads it: one zone, past its passive trip point and below its hot and
//! critical ones, so the word it gives has passive set and neither of the
//! two that shut the machine down.

use crate::consts::{at, Consts};
use crate::fan::parse_fst;
use crate::load::Aml;
use crate::probe::Probe;
use crate::tests::platform::run::evaluator;
use crate::thermal::{active_devices, judge, temperature, trips, zones};

const SSDT: &[u8] = include_bytes!("../../../../capsule_acpi/test/thermal-passive.aml");

#[test]
fn the_fixture_zone_is_passive_and_neither_hot_nor_critical() {
    let (mut aml, mut exec) = (Aml::default(), Consts::default());
    // QEMU's own DSDT comes first; an empty one stands for it here.
    aml.load_table(crate::enc::table(b"DSDT", 2, &[]), &mut exec).expect("a DSDT loads");
    aml.load_table(SSDT.to_vec(), &mut exec).expect("the fixture loads");
    let tz = at(&aml, "\\_TZ.TZPV").expect("its zone");
    assert_eq!(zones(&aml), [tz]);
    let mut probe = Probe::default();
    let t = trips(&mut aml, &mut evaluator(&mut probe), tz, &Default::default());
    assert_eq!((t.passive, t.hot, t.critical), (Some(50_050), Some(90_050), Some(100_050)));
    assert_eq!(t.faults, 0);
    let temp = temperature(&mut aml, &mut evaluator(&mut probe), tz).expect("a reading");
    assert_eq!(temp, 60_050);
    let v = judge(&t, temp, &[]);
    assert!(v.passive && !v.hot && !v.critical, "{v:?}");
    assert_eq!(t.active, [55_050]);
    assert_eq!(v.active, [true], "past the fan's level");
    let fan = at(&aml, "\\_SB.FAN0").expect("its fan");
    assert_eq!(active_devices(&mut aml, &mut evaluator(&mut probe), tz, 0), [fan]);
    let fst = aml.ns.child(fan, *b"_FST").expect("_FST");
    let o = evaluator(&mut probe)(&mut aml, fst, vec![]).expect("_FST runs");
    let s = parse_fst(&o).expect("a fan status");
    assert_eq!((s.control, s.rpm), (Some(50), Some(1800)));
}
