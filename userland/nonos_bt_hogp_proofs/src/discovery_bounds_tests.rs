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

//! Discovery's bounds, each broken in one answer of an otherwise sound
//! peripheral: a service range that runs backwards, a declaration below
//! the handle asked from or a value past its service, in the HID service
//! or the battery's, more declarations than the host keeps, and a battery
//! level that cannot be read. And a characteristic that ends its service
//! is not asked for descriptors at all.

use crate::refuse_tests::failed;
use crate::sim::devices::{NOTIFY, READ};
use crate::sim::{keyboard_mouse, Db, Run};
use nonos_bt_hogp::host::Outcome;
use nonos_bt_hogp::HogpError;
use nonos_bt_wire::att;

/// A run of `keyboard_mouse` whose first answer `pick` chooses was
/// rewritten by `edit`, played out.
fn lying(pick: impl Fn(&[u8]) -> bool, edit: impl Fn(&mut Vec<u8>)) -> (Run, Option<Outcome>) {
    for n in 0..64 {
        let (mut run, mut hit) = (Run::new(keyboard_mouse()), false);
        let (out, _) = run.go_lying(n, |a| {
            if pick(a) {
                hit = true;
                edit(a);
            }
        });
        if hit {
            return (run, out);
        }
    }
    panic!("no answer to lie in");
}

fn battery_chars(a: &[u8]) -> bool {
    a[0] == 0x09 && a.windows(2).any(|w| w == [0x19, 0x2a])
}

const PROTOCOL: Option<Outcome> = Some(Outcome::Failed(HogpError::Protocol));

#[test]
fn a_service_range_that_runs_backwards_is_refused() {
    let (_, out) = lying(
        |a| a[0] == 0x07,
        |a| {
            let start = u16::from_le_bytes([a[1], a[2]]);
            a[3..5].copy_from_slice(&(start - 1).to_le_bytes());
        },
    );
    assert_eq!(out, PROTOCOL);
}

#[test]
fn a_declaration_below_the_handle_asked_from_is_refused() {
    let (_, out) = lying(|a| a[0] == 0x09, |a| a[2..4].fill(0));
    assert_eq!(out, PROTOCOL, "in the HID service");
    let (run, _) = lying(battery_chars, |a| a[2..4].fill(0));
    assert!(run.batteries.is_empty(), "in the battery service");
}

#[test]
fn a_battery_value_past_its_service_is_refused() {
    let (run, _) = lying(battery_chars, |a| a[5..7].copy_from_slice(&0xfff0u16.to_le_bytes()));
    assert!(run.batteries.is_empty());
    assert!(!run.sent.contains(&att::read(0xfff0)), "a read outside the service");
}

#[test]
fn a_battery_level_that_cannot_be_read_is_not_kept() {
    let (run, _) = lying(battery_chars, |a| a[4] &= !READ);
    assert!(run.batteries.is_empty());
}

#[test]
fn more_declarations_than_the_host_keeps_are_refused() {
    let db = (0..65).fold(Db::default().service(0x1812), |db, _| db.char(READ, 0x2a4b, &[0]));
    failed(&mut Run::new(db), HogpError::TooMany);
}

#[test]
fn a_characteristic_that_ends_its_service_is_not_asked_for_descriptors() {
    let db = Db::default().service(0x1812).char(READ | NOTIFY, 0x2a22, &[0; 8]).service(0x180f);
    let mut run = Run::new(db);
    failed(&mut run, HogpError::NoCccd);
    let backwards = |p: &&Vec<u8>| {
        p[0] == 0x04 && u16::from_le_bytes([p[1], p[2]]) > u16::from_le_bytes([p[3], p[4]])
    };
    assert!(!run.sent.iter().any(|p| backwards(&p)), "Find Information over no handles");
}
