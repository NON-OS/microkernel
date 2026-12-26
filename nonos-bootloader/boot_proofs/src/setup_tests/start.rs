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

//! The choices setup opens with (setup/start.rs): a developer's emulation
//! image starts its network until a person has been through setup.

use crate::handoff::types::setup::*;
use crate::setup::saved::{Loaded, Refused, Settings};
use crate::setup::start::opening;

fn kept(network: u8, by_menu: bool) -> Loaded {
    let mut choices = DEFAULTS;
    choices.set(NETWORK, network);
    Loaded::Kept { settings: Settings { choices, dma: false, by_menu }, sealed: false }
}

#[test]
fn an_emulation_image_starts_its_network_until_a_person_chooses() {
    assert!(opening(&Loaded::None, true).network());
    // The boot menu kept only the consent: no person has been through setup.
    assert!(opening(&kept(NETWORK_OFF, true), true).network());
}

#[test]
fn what_a_person_chose_stands_on_an_emulation_image_too() {
    assert!(!opening(&kept(NETWORK_OFF, false), true).network());
    assert_eq!(opening(&kept(NETWORK_WIRED, false), true).get(NETWORK), NETWORK_WIRED);
}

#[test]
fn any_other_image_starts_with_the_network_off_until_a_person_chooses() {
    assert!(!opening(&Loaded::None, false).network());
    assert!(!opening(&kept(NETWORK_OFF, true), false).network());
    assert!(opening(&kept(NETWORK_ON, false), false).network());
}

#[test]
fn a_refused_record_that_asked_for_hardened_opens_hardened() {
    for emulation in [false, true] {
        for hardened in [false, true] {
            let l = Loaded::Refused { why: Refused::Older, hardened };
            assert_eq!(opening(&l, emulation).get(POLICY), hardened as u8);
        }
        assert_eq!(opening(&Loaded::None, emulation).get(POLICY), 0);
    }
}
