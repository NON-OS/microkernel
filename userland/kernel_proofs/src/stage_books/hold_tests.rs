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
//! The lock of the books as the kernel holds it (ADR 0004, teardown page, and
//! minor 1 of the hostile review): every hold, read over every stage file of
//! the flow and of the books, asks no frame, clock or console and allocates
//! nothing, so no allocator or heap lock is taken under it.

/// The lock of the books is never held while the frames, the clock or the
/// console are asked: no hold, on one line or many, in any flow file names
/// another hand; and no step on the books, run in that hold, allocates.
#[test]
fn no_hold_of_the_books_asks_a_hand_or_allocates() {
    let dir =
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/syscall/microkernel/capsule_load/stage");
    let mut files: Vec<_> = std::fs::read_dir(dir).expect("the stage").flatten().collect();
    files.sort_by_key(std::fs::DirEntry::file_name);
    let (mut flows, mut books) = (0, 0);
    for f in files {
        let name = f.file_name().into_string().expect("a name");
        let src = std::fs::read_to_string(f.path()).expect("a stage file");
        if name.starts_with("flow") {
            flows += 1;
            for body in holds(&src) {
                for hand in HANDS {
                    assert!(!body.contains(hand), "{name}: {body}");
                }
            }
        } else if name.starts_with("books") {
            books += 1;
            for what in HANDS.iter().chain(&ALLOCS) {
                assert!(!src.contains(what), "{name} under the lock: {what}");
            }
        }
    }
    assert_eq!((flows, books), (3, 5), "the flow and books files");
}

/// What allocates: a constructor of an owning type, or a call that grows one.
const ALLOCS: [&str; 9] =
    ["Vec::", "Box::", "String::", "Arc::new", "vec!", "format!", "push(", "extend", ".collect"];

const HANDS: [&str; 8] = [
    "h.zero(",
    "h.claim(",
    "h.free(",
    "h.line(",
    "h.pause(",
    "h.second(",
    "h.free_frames(",
    "h.promise(",
];

/// The argument of every `h.hold(` call, to its matching parenthesis.
fn holds(src: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for (at, _) in src.match_indices("h.hold(") {
        let body = &src[at + "h.hold(".len()..];
        let mut depth = 1;
        let end = body.char_indices().find(|&(_, c)| {
            depth += match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            depth == 0
        });
        out.push(&body[..end.expect("a closed hold").0]);
    }
    out
}
