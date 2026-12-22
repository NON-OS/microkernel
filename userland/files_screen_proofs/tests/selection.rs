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

//! What the Files window acts on and can take back (capsule_file_manager
//! selection.rs, selection_acting.rs, undo.rs, undo_record.rs): a toggle
//! checks and unchecks the entry under the cursor alone; an action takes the
//! checked entries, or the one under the cursor when none is; the undo stack
//! keeps its last sixteen; and a confirmed delete empties it.

use files_screen_proofs::fm::entries::build_entries;
use files_screen_proofs::fm::selection::toggle;
use files_screen_proofs::fm::selection_acting::acting;
use files_screen_proofs::fm::state::{PromptKind, State};
use files_screen_proofs::fm::undo::Op;
use files_screen_proofs::fm::undo_record::record;

fn three() -> State {
    let mut s = State::new();
    let paths = ["/a.md", "/b.md", "/c.md"].map(String::from);
    s.entries = build_entries("/", &paths);
    s
}

fn paths(v: &[(String, bool)]) -> Vec<&str> {
    v.iter().map(|(p, _)| p.as_str()).collect()
}

#[test]
fn a_toggle_checks_and_unchecks_the_entry_under_the_cursor_alone() {
    let mut s = three();
    for at in [0, 1] {
        s.cursor = at;
        toggle(&mut s);
    }
    assert_eq!(s.selected, ["/a.md", "/b.md"]);
    toggle(&mut s);
    assert_eq!(s.selected, ["/a.md"], "b unchecked, a kept");
}

#[test]
fn an_action_takes_the_checked_entries_or_else_the_one_under_the_cursor() {
    let mut s = three();
    s.cursor = 2;
    assert_eq!(paths(&acting(&s)), ["/c.md"], "nothing checked: the cursor's");
    s.cursor = 0;
    toggle(&mut s);
    s.cursor = 2;
    assert_eq!(paths(&acting(&s)), ["/a.md"], "the checked one, not the cursor's");
}

#[test]
fn the_undo_stack_keeps_sixteen_and_a_confirmed_delete_empties_it() {
    let mut s = State::new();
    for i in 0..16 {
        record(&mut s, PromptKind::NewFile, &format!("/{i}"), "", None);
    }
    let mut first = None;
    for _ in 0..16 {
        first = s.undo.pop();
    }
    assert!(matches!(first, Some(Op::Unlink { path }) if path == "/0"), "all sixteen kept");
    record(&mut s, PromptKind::NewFile, "/x", "", None);
    record(&mut s, PromptKind::Delete, "/x", "n", None);
    assert!(!s.undo.is_empty(), "a delete not confirmed keeps it");
    record(&mut s, PromptKind::Delete, "/x", "y", None);
    assert!(s.undo.is_empty(), "a confirmed delete empties it");
}
