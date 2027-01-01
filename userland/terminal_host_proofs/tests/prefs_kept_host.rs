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

//! vfs keeps a file for the program that made it, and one read from the disk
//! at boot has no maker: the preferences are unlinked, then written, then
//! kept, so a change made after a restart reaches the disk.

const STORE: &str = include_str!("../../capsule_terminal/src/term/prefs/store.rs");

#[test]
fn the_preferences_are_made_afresh_before_they_are_kept() {
    let save = &STORE[STORE.find("pub fn save(").expect("the save")..];
    let at = |call: &str| save.find(call).unwrap_or_else(|| panic!("no {call}"));
    let unlink = at("vfs::unlink(pid, paths::PREFS)");
    let write = at("vfs::write_file(pid, paths::PREFS");
    let keep = at("vfs::persist(pid, paths::PREFS)");
    assert!(unlink < write && write < keep, "{unlink} {write} {keep}");
}
