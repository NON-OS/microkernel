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

//! A setting of the loader is taken only from a variable the loader wrote.

use crate::boot_entry::kept::{keep, taken, Variable, KEPT};

/// Firmware that keeps one variable, as the specification has it: a write
/// with other attributes than the variable has is refused.
#[derive(Default)]
struct Firmware {
    at: Option<(Vec<u8>, u32)>,
    keeps_deleted: bool,
    drops_writes: bool,
}

impl Variable for Firmware {
    fn get(&self) -> Option<(Vec<u8>, u32)> {
        self.at.clone()
    }
    fn delete(&mut self) -> bool {
        if !self.keeps_deleted {
            self.at = None;
        }
        !self.keeps_deleted
    }
    fn set(&mut self, value: &[u8]) -> bool {
        if self.at.as_ref().is_some_and(|(_, a)| *a != KEPT) {
            return false;
        }
        if !self.drops_writes {
            self.at = Some((value.to_vec(), KEPT));
        }
        true
    }
}

#[test]
fn only_the_attributes_of_the_loader_are_taken() {
    assert_eq!(KEPT, 3);
    for attributes in 0..=0xFF {
        let v = Firmware { at: Some((vec![1], attributes)), ..Default::default() };
        assert_eq!(taken(&v).is_some(), attributes == 3, "{attributes:#x}");
    }
    assert_eq!(taken(&Firmware::default()), None);
}

#[test]
fn a_variable_of_another_system_is_replaced_by_the_choice_of_the_person() {
    for attributes in [2, 6, 7, 0x23, 0x27] {
        for value in [0u8, 1] {
            let mut v = Firmware { at: Some((vec![1], attributes)), ..Default::default() };
            assert!(keep(&mut v, &[value]));
            assert_eq!(taken(&v), Some(vec![value]));
        }
    }
}

#[test]
fn a_write_that_did_not_hold_is_said() {
    let odd = Some((vec![1], 7));
    let mut v = Firmware { at: odd.clone(), keeps_deleted: true, ..Default::default() };
    assert!(!keep(&mut v, &[1]));
    assert_eq!((taken(&v), v.at), (None, odd));
    let mut v = Firmware { at: Some((vec![0], 3)), drops_writes: true, ..Default::default() };
    assert!(!keep(&mut v, &[1]));
    assert!(keep(&mut v, &[0]));
}

#[test]
fn every_setting_goes_through_the_rule_and_a_failed_write_is_told() {
    const VARS: &str = include_str!("../../src/boot_entry/vars.rs");
    for name in ["look", "menu_next", "vars"] {
        let source = match name {
            "look" => include_str!("../../src/boot_entry/look.rs"),
            "menu_next" => include_str!("../../src/boot_entry/menu_next.rs"),
            _ => VARS,
        };
        assert!(!source.contains("read(rt, RECORD") && !source.contains("read(rt, DMA_CONSENT"));
        assert!(source.contains("kept(rt, "), "{name}");
        assert!(source.contains("keep(rt, "), "{name}");
    }
    let old = &VARS[VARS.find("pub fn old_consent(").expect("the older consent")..];
    assert!(old.contains("kept::taken(&own).as_deref() == Some(&[1u8][..])"));
    let menu = include_str!("../../src/bootmenu/run.rs");
    assert!(menu.contains("f.unkept = !setup::switch_dma(st, !setup::dma_consent());"));
    let store = include_str!("../../src/setup/store.rs");
    assert!(store.contains("|record| keep(&mut Own(rt, NAME), record)"));
    assert!(store.contains("Some((raw, KEPT)) => saved::load("));
}
