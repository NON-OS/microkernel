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

//! cd and rm on a path that is not there or that vfs refuses: each says it
//! in strerror's words, with the operand as it was typed, and changes
//! nothing it was refused.

use super::cd::cd;
use super::rm::rm;
use crate::clients::vfs;
use crate::fixtures::state;

fn rows(st: &crate::term::state::State) -> Vec<String> {
    st.scrollback.rows.iter().map(|r| String::from_utf8(r.1.clone()).expect("utf-8")).collect()
}

#[test]
fn cd_into_a_directory_goes_there_and_says_nothing() {
    vfs::put_dir(b"/home/nonos/docs");
    let mut st = state();
    cd(&mut st, &[b"cd", b"docs"]);
    assert_eq!(st.cwd.as_bytes(), b"/home/nonos/docs");
    assert!(rows(&st).is_empty());
}

#[test]
fn cd_says_what_stands_in_its_way() {
    vfs::put(b"/home/nonos/notes.txt", b"hi".to_vec());
    vfs::put_dir(b"/home/nonos/locked");
    vfs::refuse(b"/home/nonos/locked", -13);
    vfs::put_dir(b"/home/nonos/gone");
    vfs::refuse(b"/home/nonos/gone", -19);
    let mut st = state();
    for arg in [&b"nowhere"[..], b"notes.txt", b"locked", b"gone", b"/system/x"] {
        cd(&mut st, &[b"cd", arg]);
    }
    assert_eq!(
        rows(&st),
        [
            "cd: nowhere: No such file or directory",
            "cd: notes.txt: Not a directory",
            "cd: locked: Permission denied",
            "cd: gone: No such device",
            "cd: /system/x: No such file or directory",
        ]
    );
    assert_eq!(st.cwd.as_bytes(), b"/home/nonos", "it stayed where it was");
}

#[test]
fn rm_says_each_path_it_cannot_remove_and_removes_the_rest() {
    vfs::put(b"/home/nonos/a.txt", b"a".to_vec());
    vfs::put(b"/home/nonos/kept.txt", b"k".to_vec());
    vfs::refuse(b"/home/nonos/kept.txt", -13);
    vfs::put_dir(b"/home/nonos/full");
    vfs::put(b"/home/nonos/full/f", b"f".to_vec());
    vfs::put(b"/home/nonos/busy", b"b".to_vec());
    vfs::refuse(b"/home/nonos/busy", -16);
    let mut st = state();
    rm(&mut st, &[b"rm", b"gone.txt", b"a.txt", b"kept.txt", b"full", b"busy"]);
    assert_eq!(
        rows(&st),
        [
            "rm: cannot remove 'gone.txt': No such file or directory",
            "rm: cannot remove 'kept.txt': Permission denied",
            "rm: cannot remove 'full': Directory not empty",
            "rm: cannot remove 'busy': Device or resource busy",
        ]
    );
    assert!(!vfs::holds(b"/home/nonos/a.txt"), "what it could remove went");
    assert!(vfs::holds(b"/home/nonos/kept.txt") && vfs::holds(b"/home/nonos/full/f"));
}

#[test]
fn rm_f_says_nothing_and_rm_r_takes_the_directory_whole() {
    vfs::put_dir(b"/home/nonos/tree");
    vfs::put(b"/home/nonos/tree/leaf", b"l".to_vec());
    let mut st = state();
    rm(&mut st, &[b"rm", b"-f", b"gone.txt"]);
    rm(&mut st, &[b"rm", b"-r", b"tree"]);
    assert!(rows(&st).is_empty());
    assert!(!vfs::holds(b"/home/nonos/tree") && !vfs::holds(b"/home/nonos/tree/leaf"));
}

#[test]
fn no_line_carries_a_number() {
    for status in [-1, -5, -9, -11, -12, -17, -20, -21, -22, -24, -28, -30, -36, -90, -77, -200] {
        vfs::put(b"/home/nonos/n", b"n".to_vec());
        vfs::refuse(b"/home/nonos/n", status);
        let mut st = state();
        rm(&mut st, &[b"rm", b"n"]);
        cd(&mut st, &[b"cd", b"n"]);
        for line in rows(&st) {
            let (_, why) = line.rsplit_once(": ").expect("a reason");
            assert!(!why.bytes().any(|b| b.is_ascii_digit()), "{status}: {line}");
        }
    }
}
