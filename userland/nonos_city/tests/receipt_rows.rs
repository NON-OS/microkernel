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
//! A receipt shown in the city: seven links in the order of the spec, each not
//! checked until a checker reports, a seal only when every link passed, and
//! a local build always called a local build.

use nonos_city::world::{rows, sealed, Check, Checked, LINK_NAMES};
use nonos_city::City;
use nonos_eventlog::{Admission, Event, Receipt};

fn receipt(admission: Admission) -> Receipt {
    Receipt { id: [0xab; 32], elf_digest: [0x01; 32], admission }
}

fn passed(extra_axioms: u32) -> Checked {
    Checked { links: core::array::from_fn(|_| Check::Passed), extra_axioms }
}

#[test]
fn an_unchecked_receipt_shows_every_link_not_checked_and_no_seal() {
    let r = rows(&receipt(Admission::Vendor), None);
    assert_eq!(r.each_ref().map(|row| row.name), LINK_NAMES);
    assert_eq!(r.each_ref().map(|row| row.link), [1, 2, 3, 4, 5, 6, 7]);
    assert!(r.iter().all(|row| row.check == Check::NotChecked));
    assert_eq!(r[3].says, "", "no axiom count is shown before a checker gives one");
    assert!(!sealed(None));
}

#[test]
fn the_rows_say_what_the_receipt_event_carries() {
    let r = rows(&receipt(Admission::DeveloperRoot), None);
    assert_eq!(r[2].says, "ELF 0101010101010101");
    assert_eq!(r[4].says, "kind 3: developer root");
    assert_eq!(r[6].says, "receipt abababababababab");
}

#[test]
fn a_local_build_is_always_called_a_local_build() {
    for checked in [None, Some(passed(0))] {
        let r = rows(&receipt(Admission::LocalBuild), checked.as_ref());
        assert_eq!(r[4].says, "kind 4: local build");
    }
}

#[test]
fn a_seal_needs_every_link_passed() {
    let all = passed(74);
    assert!(sealed(Some(&all)));
    assert_eq!(rows(&receipt(Admission::Vendor), Some(&all))[3].says, "74 extra axioms");
    for i in 0..7 {
        let mut one_failed = all.clone();
        one_failed.links[i] = Check::Failed("the quote's challenge is not link 6".into());
        assert!(!sealed(Some(&one_failed)), "link {} failed", i + 1);
        let shown = rows(&receipt(Admission::Vendor), Some(&one_failed));
        assert_eq!(shown[i].check, one_failed.links[i]);
        let mut one_unchecked = all.clone();
        one_unchecked.links[i] = Check::NotChecked;
        assert!(!sealed(Some(&one_unchecked)));
    }
}

#[test]
fn the_city_keeps_the_latest_receipt_for_each_program() {
    let mut city = City::new();
    let first = receipt(Admission::LocalBuild);
    let later = Receipt { id: [0xcd; 32], ..first };
    city.apply_event(1, &Event::Receipt(first));
    city.apply_event(2, &Event::Receipt(later));
    assert_eq!(city.receipts.len(), 1);
    assert_eq!(city.receipts.get(&first.elf_digest), Some(&later));
}
