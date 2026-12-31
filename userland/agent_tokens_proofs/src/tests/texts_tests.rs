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

//! The texts of a vocabulary: found by place and by text as the map they
//! replaced found them, and kept in few blocks.

use agent_tokens::texts::Texts;
use std::collections::BTreeMap;

fn of(list: &[&str]) -> Texts {
    Texts::of(list.iter()).unwrap_or_else(|| panic!("the texts are read"))
}

#[test]
fn a_text_is_found_whole_and_never_by_its_head() {
    let t = of(&["he", "", "hel", "h", "Ġw", "hello"]);
    assert_eq!(
        (t.get(0), t.get(1), t.get(5), t.get(6)),
        (Some("he"), Some(""), Some("hello"), None)
    );
    assert_eq!((t.find(["he"]), t.find(["hel"]), t.find([""])), (Some(0), Some(2), Some(1)));
    assert_eq!((t.find(["hell"]), t.find(["Ġ"]), t.find(["z"])), (None, None, None));
    assert_eq!(t.iter().collect::<Vec<_>>(), ["he", "", "hel", "h", "Ġw", "hello"]);
    assert_eq!(of(&[]).find(["he"]), None);
}

#[test]
fn a_merge_is_found_by_its_two_sides() {
    let t = of(&["h e", "he l", "h el"]);
    assert_eq!(t.find(["he", " ", "l"]), Some(1));
    assert_eq!(t.find(["h", " ", "el"]), Some(2));
    assert_eq!(t.find(["hel", " ", ""]), None);
}

#[test]
fn every_text_of_a_long_list_is_found_as_a_map_finds_it() {
    let list: Vec<String> =
        (0..20_000u32).map(|i| format!("{:x}", i.wrapping_mul(7919) % 9973)).collect();
    let t = Texts::of(list.iter()).unwrap_or_else(|| panic!("the texts are read"));
    let map: BTreeMap<&str, u32> = list.iter().zip(0..).map(|(s, i)| (s.as_str(), i)).collect();
    for (s, i) in &map {
        assert_eq!(t.find([s]), Some(*i), "{s}: the later of two equal texts");
    }
    assert!((9973..10_100u32).all(|i| t.find([&format!("{i:x}")]).is_none()));
}
