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

//! Every setting the panel has is searchable (O-A10): each row the cursor
//! stops on, in every section (a field, a knob, an action, a wallpaper, an
//! the network of app), is found by what it says, and choosing that result
//! lands the cursor on that very row.

use std::collections::BTreeMap;

use crate::settings::schema::field_count;
use crate::settings::section::SECTIONS;
use crate::settings::ui::results::at;

/// Every result for `query`: (section index, cursor index) to what it says.
fn results(query: &str) -> Vec<((usize, usize), &'static [u8])> {
    (0..).map_while(|n| at(query, n)).map(|(s, i, l)| ((s.index(), i), l)).collect()
}

#[test]
fn every_stop_is_found_by_its_own_words_at_its_own_place() {
    // Every label holds a letter or a digit, so these reach every stop.
    let mut said: BTreeMap<(usize, usize), &'static [u8]> = BTreeMap::new();
    for c in ('a'..='z').chain('0'..='9') {
        said.extend(results(&c.to_string()));
    }
    let mut stops = 0;
    for section in SECTIONS {
        for index in 0..field_count(section) {
            stops += 1;
            let label = said.get(&(section.index(), index));
            let label = label.unwrap_or_else(|| {
                panic!("section {} stop {index} found by nothing", section.index())
            });
            let whole = core::str::from_utf8(label).expect("a label is text");
            assert!(
                results(whole).iter().any(|(at, _)| *at == (section.index(), index)),
                "searching {whole:?} does not land on section {} stop {index}",
                section.index()
            );
        }
    }
    assert_eq!(said.len(), stops, "no result lands anywhere but a stop");
    assert!(stops > 40, "the panel's stops: {stops}");
}

#[test]
fn an_empty_or_unmatched_query_finds_nothing() {
    assert!(results("").is_empty());
    assert!(results("zzzzqqqq").is_empty());
}
