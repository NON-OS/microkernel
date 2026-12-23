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

//! Every field of the store is decided for: kept over a restart, or gone
//! with the boot. `keep_of` names each one, so a field added without a
//! decision does not compile; here the list the record is made from is held
//! to the decisions, and the switches of the person to those kept.

use nonos_policy_proto::display_access::ACCESS_FIELDS;
use nonos_policy_proto::displays::SCALE_FIELDS;
use nonos_policy_proto::settings_record::{keep_of, Keep, KEPT};
use nonos_policy_proto::{decode_field, Field};

fn every() -> impl Iterator<Item = Field> {
    (0..=0xFFFF).filter_map(decode_field)
}

#[test]
fn the_record_holds_each_kept_field_once_and_no_other() {
    for f in every() {
        let times = KEPT.iter().filter(|&&k| k == f).count();
        assert_eq!(times, usize::from(keep_of(f) == Keep::Kept), "{:#x}", f as u32);
    }
    let known: Vec<u32> = every().map(|f| f as u32).collect();
    assert!(KEPT.iter().all(|&f| known.contains(&(f as u32))), "a kept field no id decodes to");
}

#[test]
fn how_a_person_reads_the_screen_is_kept() {
    let of_each_display = SCALE_FIELDS.into_iter().chain(ACCESS_FIELDS);
    let of_the_theme =
        [Field::Theme, Field::HighContrast, Field::FontSize, Field::AnimationsEnabled];
    for f in of_each_display.chain(of_the_theme) {
        assert_eq!(keep_of(f), Keep::Kept, "{:#x}", f as u32);
    }
}

#[test]
fn a_record_never_says_whether_to_keep_or_that_a_protection_is_off() {
    assert_eq!(keep_of(Field::Persistent), Keep::Session);
    for f in every().filter(|&f| (0x0201..=0x020C).contains(&(f as u32))) {
        assert_eq!(keep_of(f) == Keep::Kept, f == Field::KernelPreempt, "{:#x}", f as u32);
    }
}
