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

//! A host memory buffer the memory ran short for: not offered, said in
//! plain words, and the disk served without one.

use crate::admin::hmb::{enough, BELOW_MINIMUM, NO_LIST};
use crate::log::Line;

#[test]
fn a_buffer_below_the_minimum_or_empty_is_not_offered() {
    assert!(!enough(0, 0), "no pages at all");
    assert!(!enough(0, 16));
    assert!(!enough(15, 16));
    assert!(enough(16, 16));
    assert!(enough(32, 16));
    assert!(enough(1, 0), "a controller with no minimum takes any");
}

#[test]
fn the_lines_say_memory_was_short_and_fit_whole() {
    for what in [NO_LIST, BELOW_MINIMUM] {
        let text = core::str::from_utf8(what).unwrap();
        assert!(text.contains("too little memory is free"), "{text}");
        assert!(text.contains("served without one"), "{text}");
    }
    let mut line = Line::new();
    line.text(BELOW_MINIMUM).dec(u32::MAX as u64);
    let said = core::str::from_utf8(line.finish()).unwrap().to_string();
    assert!(said.starts_with("nvme: host memory buffer not offered"), "{said}");
    assert!(said.trim_end().ends_with("pages had 4294967295"), "cut short: {said}");
    let mut none = Line::new();
    none.text(BELOW_MINIMUM).dec(0);
    assert!(core::str::from_utf8(none.finish()).unwrap().trim_end().ends_with("pages had 0"));
}
