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
//! The heap of a class is backed only once the disk is read, and only for
//! the class it carries: a machine without the models backed several GiB
//! at its start, mapped and zeroed with interrupts held off, then gave them
//! back, or with room to spare held them all its run for no model.

use crate::sizing::to_back;

const MAIN: &str = include_str!("../../capsule_tide/src/main.rs");
const MEMORY: &str = include_str!("../../capsule_tide/src/memory.rs");

const GIB: u64 = 1 << 30;

#[test]
fn only_the_class_the_disk_carries_is_backed() {
    assert_eq!(to_back(None, 5 * GIB), None, "no class carried: nothing backed");
    assert_eq!(to_back(Some(2 * GIB), 5 * GIB), Some(2 * GIB), "a smaller class: its heap");
    assert_eq!(to_back(Some(5 * GIB), 5 * GIB), Some(5 * GIB));
    assert_eq!(to_back(Some(6 * GIB), 5 * GIB), Some(5 * GIB), "never past the reserve");
}

#[test]
fn the_heap_is_backed_after_the_disk_is_read() {
    assert!(MAIN.contains("server::run(memory::back(on_disk::settle(sized)))"));
    let init = MEMORY.find("pub fn init()").expect("init");
    assert!(!MEMORY[init..].contains("heap_back::back("), "nothing backed before the disk");
    assert!(
        MEMORY.contains("let backed = want.is_some_and(|w| crate::heap_back::back(w, weights));")
    );
}
