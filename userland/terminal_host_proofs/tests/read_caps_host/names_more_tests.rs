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

//! Hostile names in grep, find, tree, stat, head, tail and wc: each name a
//! row holds is shown as a line shows it, and a path one cannot read is
//! said in strerror's words with the name shown.

use super::find::find;
use super::grep::grep;
use super::head::head;
use super::names_tests::{all_shown, at, text, BIDI, CLEAR, TITLE, TWO_ROWS};
use super::stat::stat;
use super::tail::tail;
use super::tree::tree;
use super::wc::wc;
use crate::clients::vfs;
use crate::fixtures::state;

/// A directory `d` holding the hostile names, each file holding `hit`.
fn dir_of_names() {
    vfs::put_dir(b"/home/nonos/d");
    for n in [TITLE, CLEAR, TWO_ROWS, BIDI.as_bytes()] {
        vfs::put(&[&b"/home/nonos/d/"[..], n].concat(), b"hit\n".to_vec());
    }
}

/// A row with grep's highlight taken out: the colour is the one escape a
/// row may hold, put there by grep itself.
fn unpainted(row: &str) -> String {
    row.replace("\x1b[1;33m", "").replace("\x1b[0m", "")
}

#[test]
fn grep_labels_each_hostile_file_with_its_name_shown() {
    dir_of_names();
    let mut st = state();
    grep(&mut st, &[b"grep", b"-r", b"hit", b"d"]);
    let rows: Vec<String> = text(&st.scrollback.rows).iter().map(|r| unpainted(r)).collect();
    assert_eq!(
        rows,
        [
            "/home/nonos/d/^[[2Jc:hit",
            "/home/nonos/d/^[]0;owned^Gt:hit",
            "/home/nonos/d/a^Jb:hit",
            "/home/nonos/d/<U+202E>gnp.exe:hit",
        ]
    );
    assert!(rows.iter().all(|r| !r.chars().any(nonos_shell::edit::width::is_unsafe)));
    let mut st = state();
    grep(&mut st, &[b"grep", b"-rc", b"hit", b"d"]);
    assert!(all_shown(&st));
    assert_eq!(text(&st.scrollback.rows)[1], "/home/nonos/d/^[]0;owned^Gt:1");
}

#[test]
fn grep_says_a_hostile_file_it_cannot_read_as_shown() {
    let mut st = state();
    grep(&mut st, &[b"grep", b"x", CLEAR]);
    assert_eq!(text(&st.scrollback.rows), ["grep: ^[[2Jc: No such file or directory"]);
}

#[test]
fn find_lists_each_hostile_path_shown() {
    dir_of_names();
    let mut st = state();
    find(&mut st, &[b"find", b"d"]);
    assert_eq!(
        text(&st.scrollback.rows),
        [
            "/home/nonos/d/^[[2Jc",
            "/home/nonos/d/^[]0;owned^Gt",
            "/home/nonos/d/a^Jb",
            "/home/nonos/d/<U+202E>gnp.exe",
        ]
    );
    let mut st = state();
    find(&mut st, &[b"find", b"d", b"-name", b"a*"]);
    assert_eq!(text(&st.scrollback.rows), ["/home/nonos/d/a^Jb"]);
}

#[test]
fn tree_draws_each_hostile_name_shown() {
    dir_of_names();
    let mut st = state();
    tree(&mut st, &[b"tree", b"d"]);
    assert_eq!(
        text(&st.scrollback.rows),
        [
            "/home/nonos/d/",
            "|-- ^[[2Jc",
            "|-- ^[]0;owned^Gt",
            "|-- a^Jb",
            "`-- <U+202E>gnp.exe",
            "0 directories, 4 files",
        ]
    );
    assert!(all_shown(&st));
}

#[test]
fn find_and_tree_say_a_refused_listing_in_plain_words() {
    vfs::put_dir(b"/home/nonos/d");
    vfs::refuse(b"/home/nonos/d/", -13);
    let mut st = state();
    find(&mut st, &[b"find", b"d"]);
    tree(&mut st, &[b"tree", b"d"]);
    assert_eq!(
        text(&st.scrollback.rows),
        ["find: d: Permission denied", "tree: d: Permission denied"]
    );
    let mut st = state();
    find(&mut st, &[b"find", &[b'q'; 300]]);
    assert_eq!(
        text(&st.scrollback.rows),
        [format!("find: {}: File name too long", "q".repeat(300))]
    );
}

#[test]
fn stat_shows_a_hostile_path_and_says_a_missing_one_plainly() {
    vfs::put(&at(TITLE), b"hit".to_vec());
    let mut st = state();
    stat(&mut st, &[b"stat", TITLE]);
    stat(&mut st, &[b"stat", CLEAR]);
    stat(&mut st, &[b"stat", &[b'q'; 300]]);
    let rows = text(&st.scrollback.rows);
    assert!(
        rows[0].starts_with("file 3 bytes  ") && rows[0].ends_with("  /home/nonos/^[]0;owned^Gt")
    );
    assert_eq!(rows[1], "stat: ^[[2Jc: No such file or directory");
    assert_eq!(rows[2], format!("stat: {}: File name too long", "q".repeat(300)));
    assert!(all_shown(&st));
}

#[test]
fn head_tail_and_wc_name_each_hostile_file_shown() {
    vfs::put(&at(TITLE), b"one\n".to_vec());
    vfs::put(&at(TWO_ROWS), b"two\n".to_vec());
    let mut st = state();
    head(&mut st, &[b"head", TITLE, TWO_ROWS]);
    assert_eq!(
        text(&st.scrollback.rows),
        ["==> ^[]0;owned^Gt <==", "one", "", "==> a^Jb <==", "two"]
    );
    let mut st = state();
    tail(&mut st, &[b"tail", TITLE, TWO_ROWS]);
    assert!(text(&st.scrollback.rows).contains(&"==> a^Jb <==".into()));
    assert!(all_shown(&st));
    let mut st = state();
    wc(&mut st, &[b"wc", TITLE, TWO_ROWS, CLEAR]);
    let rows = text(&st.scrollback.rows);
    assert!(rows[0].ends_with("  ^[]0;owned^Gt") && rows[1].ends_with("  a^Jb"), "{rows:?}");
    assert_eq!(rows[2], "wc: ^[[2Jc: No such file or directory");
    assert!(rows[3].ends_with("  total"));
    assert!(all_shown(&st));
}

#[test]
fn tree_draws_a_hostile_root_shown() {
    vfs::put_dir(&at(CLEAR));
    vfs::put(&[&at(CLEAR)[..], b"/f"].concat(), b"x".to_vec());
    let mut st = state();
    tree(&mut st, &[b"tree", CLEAR]);
    assert_eq!(
        text(&st.scrollback.rows),
        ["/home/nonos/^[[2Jc/", "`-- f", "0 directories, 1 file"]
    );
}
