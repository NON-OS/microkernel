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

//! The window says what a proof takes before the person agrees: about 3 GB
//! free, whether or not the machine has it.

use crate::floor::{memory_line, Memory, FLOOR_MIB, HEAP_MIB, READY, SPARE_MIB};

#[test]
fn the_floor_is_the_heap_and_the_spare_about_three_gb() {
    assert_eq!(FLOOR_MIB, HEAP_MIB + SPARE_MIB);
    assert!((2900..=3100).contains(&FLOOR_MIB), "{FLOOR_MIB} MiB is not about 3 GB");
}

#[test]
fn the_need_is_said_before_enter_whether_or_not_it_is_met() {
    let need = format!("needs {FLOOR_MIB} MiB");
    for (m, held) in [(Memory::Held, true), (Memory::Short(1024), false)] {
        let (ok, text) = memory_line(m);
        assert_eq!(ok, held);
        assert!(text.contains(&need) && text.contains("about 3 GB"), "{text}");
    }
    for m in [Memory::Unmapped, Memory::Unknown] {
        assert!(!memory_line(m).0);
    }
    let ready = core::str::from_utf8(READY).unwrap();
    assert!(ready.starts_with("Enter proves") && ready.contains("about 3 GB"), "{ready}");
}
