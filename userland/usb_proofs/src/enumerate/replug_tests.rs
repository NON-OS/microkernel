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

//! A thousand plugs and unplugs, keyboards, mice and tablets in turn, on
//! ports in rotation beside a mouse that stays with a button held: each
//! unplug lets go of exactly what that device held, leaves no endpoint
//! behind, and never touches the device that stays.

use super::drop_port::{drop_port, drop_slot};
use super::leaving::Leaving;
use crate::descriptors::HidKind;
use crate::endpoints::{ep, posted};
use nonos_libc::{reset, INPUT_KIND_BUTTON_UP as BUTTON_UP, INPUT_KIND_KEY_UP as KEY_UP};

/// The port and slot of the mouse that stays.
const STAYS: (u8, u8) = (9, 1);

#[test]
fn a_thousand_unplugs_each_let_go_of_their_own_and_nothing_else() {
    reset();
    let mut eps = vec![ep(STAYS.0, STAYS.1, 3, HidKind::Mouse)];
    eps[0].dev.feed(&[0x01, 0, 0]);
    let _ = posted();
    for i in 0..1000u32 {
        let (port, slot) = (1 + (i % 8) as u8, 2 + (i % 200) as u8);
        let key = (i % 26) as u8;
        let (kind, report, held): (_, &[u8], _) = match i % 3 {
            0 => (
                HidKind::Keyboard,
                &[0, 0, 0x04 + key, 0, 0, 0, 0, 0],
                (KEY_UP, u32::from(b'a' + key)),
            ),
            1 => (HidKind::Mouse, &[0x02, 0, 0], (BUTTON_UP, 2)),
            _ => (HidKind::Report, &[0x04, 0, 0x40, 0, 0x40, 0], (BUTTON_UP, 3)),
        };
        eps.push(ep(port, slot, 3, kind));
        if let Some(e) = eps.last_mut() {
            e.dev.feed(report);
        }
        let _ = posted();
        assert_eq!(drop_port(&mut eps, port, &mut Leaving::new()), vec![slot], "cycle {i}");
        assert_eq!(posted(), vec![held], "cycle {i}");
        assert_eq!(eps.len(), 1, "cycle {i}");
    }
    drop_slot(&mut eps, STAYS.1, &mut Leaving::new());
    assert_eq!(posted(), vec![(BUTTON_UP, 1)], "the mouse that stayed still held its button");
    assert!(eps.is_empty());
}
