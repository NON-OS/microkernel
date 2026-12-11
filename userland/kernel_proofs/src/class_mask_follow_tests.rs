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
//! The capability table of a process opened under the word it was created with
//! (process/core/table/create.rs) and never moved again: the spawn
//! manifest, a grant and a revoke changed the word and the token, but not
//! the table class mask, so a capsule whose manifest left out IPC, or whose
//! IPC was revoked, could still make endpoints and take IPC transfers. Every
//! change now ends with the table following the word (core::mask).

const CAPS: &str = concat!(
    include_str!("../../../src/process/caps/locked.rs"),
    include_str!("../../../src/process/caps/calls.rs")
);

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

fn body(name: &str) -> String {
    let f = flat(CAPS);
    let at = f.find(&format!("fn{name}(")).unwrap_or_else(|| panic!("{name}"));
    let next = f[at + 3..].find("fn").map_or(f.len(), |i| at + 3 + i);
    f[at..next].to_string()
}

#[test]
fn every_change_to_the_word_moves_the_table() {
    let apply = body("apply");
    let reissue = apply.find("reissue(").expect("reissue");
    let follow = apply.find("follow_table(pcb)").expect("apply moves the table");
    assert!(reissue < follow, "after the word changed");
    let install = body("install_spawn");
    let publish = install.find("publish(").expect("publish");
    let moved = install.find("follow_table(pcb)").expect("the manifest moves the table");
    assert!(publish < moved);
    let follow = body("follow_table");
    assert!(follow.contains("held::set_class_mask(pcb.thread_group_id(),key,bits)"));
    assert!(follow.contains("letbits=pcb.caps_bits.load("));
}
