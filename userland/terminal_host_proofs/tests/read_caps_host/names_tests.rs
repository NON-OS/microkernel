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

//! Hostile names in ls, cat, cp, mv, rm and cd: names that hold escapes, line
//! ends, bidirectional marks or bytes that are not UTF-8, names that look
//! like flags, and names too long for vfs. Each command acts on the name's
//! own bytes, shows it as a line shows it (nonos_shell::edit::shown), so
//! no row holds a byte a terminal would act on, and says a refusal in
//! strerror's words.

use nonos_shell::edit::width::is_unsafe;

use super::cat::cat;
use super::cd::cd;
use super::cp::cp;
use super::ls;
use super::mv::mv;
use super::rm::rm;
use crate::clients::vfs;
use crate::fixtures::{said, state};
use crate::term::state::State;

const HOME: &[u8] = b"/home/nonos/";
/// Sets the window title, then shows `t`.
pub(super) const TITLE: &[u8] = b"\x1b]0;owned\x07t";
/// A link around the word `link` (a name holds no `/`, so no site).
const LINK: &[u8] = b"\x1b]8;;x\x07link\x1b]8;;\x07";
/// Clears the screen, then shows `c`.
pub(super) const CLEAR: &[u8] = b"\x1b[2Jc";
/// Two rows for one name.
pub(super) const TWO_ROWS: &[u8] = b"a\nb";
/// Reads right to left: `exe.png` on the screen.
pub(super) const BIDI: &str = "\u{202E}gnp.exe";
const FLAG: &[u8] = b"-rf";

pub(super) fn at(name: &[u8]) -> Vec<u8> {
    [HOME, name].concat()
}

pub(super) fn text(rows: &[(bool, Vec<u8>)]) -> Vec<String> {
    rows.iter().map(|(_, r)| String::from_utf8(r.clone()).expect("rows are UTF-8")).collect()
}

/// Whether no character of any row is one a terminal acts on or that reads
/// differently from what it holds.
pub(super) fn all_shown(st: &State) -> bool {
    st.scrollback
        .rows
        .iter()
        .all(|(_, r)| core::str::from_utf8(r).is_ok_and(|s| !s.chars().any(is_unsafe)))
}

fn hostile() -> Vec<Vec<u8>> {
    vec![TITLE.to_vec(), LINK.to_vec(), CLEAR.to_vec(), TWO_ROWS.to_vec(), BIDI.into(), FLAG.into()]
}

#[test]
fn ls_shows_each_hostile_name_on_one_row_with_nothing_a_terminal_acts_on() {
    hostile().iter().for_each(|n| vfs::put(&at(n), b"x".to_vec()));
    vfs::put(&at("café".as_bytes()), b"x".to_vec());
    let mut st = state();
    ls(&mut st, &[b"ls"]);
    assert_eq!(
        text(&st.scrollback.rows),
        [
            "^[[2Jc",
            "^[]0;owned^Gt",
            "^[]8;;x^Glink^[]8;;^G",
            "-rf",
            "a^Jb",
            "café",
            "<U+202E>gnp.exe",
        ]
    );
    assert!(all_shown(&st));
    // Listed again with -l, each row ends in the same shown name.
    let mut st = state();
    ls(&mut st, &[b"ls", b"-l"]);
    assert!(all_shown(&st));
    assert!(text(&st.scrollback.rows).iter().any(|r| r.ends_with(" ^[]0;owned^Gt")));
}

#[test]
fn ls_shows_a_hostile_operand_and_a_missing_one_as_shown() {
    vfs::put(&at(TITLE), b"x".to_vec());
    let mut st = state();
    ls(&mut st, &[b"ls", TITLE, CLEAR]);
    let rows = text(&st.scrollback.rows);
    assert_eq!(rows[0], "^[]0;owned^Gt");
    assert_eq!(rows[1], "");
    assert_eq!(rows[2], "ls: cannot access '/home/nonos/^[[2Jc': No such file or directory");
    assert!(all_shown(&st));
}

#[test]
fn ls_says_an_option_it_does_not_know_as_one_shown_character() {
    for (arg, said_back) in [
        ("-é".as_bytes(), "ls: unrecognized option -- é"),
        (b"-l\x1b[2J", "ls: unrecognized option -- ^["),
        (b"-\xff", "ls: unrecognized option -- \u{FFFD}"),
    ] {
        let mut st = state();
        ls(&mut st, &[b"ls", arg]);
        assert_eq!(text(&st.scrollback.rows), [said_back], "{arg:?}");
    }
}

#[test]
fn a_long_name_is_listed_whole() {
    let long = vec![b'n'; 240];
    vfs::put(&at(&long), b"x".to_vec());
    let mut st = state();
    ls(&mut st, &[b"ls"]);
    assert!(text(&st.scrollback.rows).contains(&"n".repeat(240)));
}

#[test]
fn rm_removes_each_hostile_name_by_its_own_bytes() {
    let names = hostile();
    names.iter().for_each(|n| vfs::put(&at(n), b"x".to_vec()));
    vfs::put(&at(b"keep"), b"x".to_vec());
    let mut args: Vec<&[u8]> = vec![b"rm", b"--"];
    args.extend(names.iter().map(Vec::as_slice));
    let mut st = state();
    rm(&mut st, &args);
    assert!(st.scrollback.rows.is_empty());
    assert!(names.iter().all(|n| !vfs::holds(&at(n))));
    assert!(vfs::holds(&at(b"keep")), "nothing else");
}

/// A name that looks like a flag is a flag where one may stand, as in
/// every shell: `rm -rf` alone removes nothing, and `--` or `./` names it.
#[test]
fn a_flag_like_name_is_a_name_after_two_dashes_or_a_path() {
    vfs::put(&at(FLAG), b"x".to_vec());
    vfs::put(&at(b"-n"), b"x".to_vec());
    let mut st = state();
    rm(&mut st, &[b"rm", FLAG]);
    assert!(vfs::holds(&at(FLAG)) && st.scrollback.rows.is_empty());
    rm(&mut st, &[b"rm", b"./-rf"]);
    assert!(!vfs::holds(&at(FLAG)));
    rm(&mut st, &[b"rm", b"--", b"-n"]);
    assert!(!vfs::holds(&at(b"-n")));
    rm(&mut st, &[b"rm", b"-z"]);
    assert_eq!(text(&st.scrollback.rows), ["rm: unknown flag -z"]);
}

#[test]
fn rm_says_a_refused_or_missing_hostile_name_as_shown() {
    vfs::put(&at(TITLE), b"x".to_vec());
    vfs::refuse(&at(TITLE), -13);
    let mut st = state();
    rm(&mut st, &[b"rm", TITLE, TWO_ROWS, b"\xff\xfe"]);
    assert_eq!(
        text(&st.scrollback.rows),
        [
            "rm: cannot remove '^[]0;owned^Gt': Permission denied",
            "rm: cannot remove 'a^Jb': No such file or directory",
            "rm: cannot remove '\u{FFFD}\u{FFFD}': No such file or directory",
        ]
    );
    assert!(vfs::holds(&at(TITLE)));
    let mut st = state();
    cd(&mut st, &[b"cd", CLEAR]);
    assert_eq!(text(&st.scrollback.rows), ["cd: ^[[2Jc: No such file or directory"]);
    let mut st = state();
    rm(&mut st, &[b"rm", &[b'x'; 300]]);
    assert_eq!(
        text(&st.scrollback.rows),
        [format!("rm: cannot remove '{}': File name too long", "x".repeat(300))]
    );
}

#[test]
fn cat_reads_a_hostile_or_flag_like_name_and_says_one_it_cannot_as_shown() {
    vfs::put(&at(TITLE), b"inside".to_vec());
    vfs::put(&at(b"-n"), b"dash".to_vec());
    let mut st = state();
    cat(&mut st, &[b"cat", TITLE, b"--", b"-n", CLEAR, &[b'y'; 300]]);
    assert_eq!(
        text(&st.scrollback.rows),
        [
            "inside".into(),
            "dash".into(),
            "cat: ^[[2Jc: No such file or directory".into(),
            format!("cat: {}: File name too long", "y".repeat(300)),
        ]
    );
    let mut st = state();
    cat(&mut st, &[b"cat", b"./-n"]);
    assert_eq!(st.scrollback.rows, said(false, b"dash"));
}

#[test]
fn mv_and_cp_move_a_hostile_or_flag_like_name_by_its_own_bytes() {
    vfs::put(&at(TITLE), b"t".to_vec());
    vfs::put(&at(FLAG), b"f".to_vec());
    let mut st = state();
    mv(&mut st, &[b"mv", b"--", FLAG, b"plain"]);
    cp(&mut st, &[b"cp", TITLE, TWO_ROWS]);
    assert!(st.scrollback.rows.is_empty());
    assert_eq!(
        vfs::moves(),
        [("rename", at(FLAG), at(b"plain")), ("copy", at(TITLE), at(TWO_ROWS))]
    );
    assert!(!vfs::holds(&at(FLAG)) && vfs::holds(&at(b"plain")));
    assert!(vfs::holds(&at(TITLE)) && vfs::holds(&at(TWO_ROWS)));
}

#[test]
fn mv_and_cp_say_a_refusal_in_plain_words_with_both_names_shown() {
    vfs::put(&at(TITLE), b"t".to_vec());
    vfs::refuse(&at(TITLE), -13);
    let long = [b'z'; 300];
    let mut st = state();
    mv(&mut st, &[b"mv", TITLE, CLEAR]);
    cp(&mut st, &[b"cp", b"nope", b"b"]);
    mv(&mut st, &[b"mv", &long, b"b"]);
    cp(&mut st, &[b"cp", b"-x", b"a", b"b"]);
    mv(&mut st, &[b"mv", "-é".as_bytes(), b"a", b"b"]);
    mv(&mut st, &[b"mv", b"a"]);
    assert_eq!(
        text(&st.scrollback.rows),
        [
            "mv: cannot move '^[]0;owned^Gt' to '^[[2Jc': Permission denied".into(),
            "cp: cannot copy 'nope' to 'b': No such file or directory".into(),
            format!("mv: cannot move '{}' to 'b': File name too long", "z".repeat(300)),
            "cp: unknown flag -x".into(),
            "mv: unknown flag -é".into(),
            "usage: mv <src> <dst>".into(),
        ]
    );
    assert!(all_shown(&st));
    let asked: Vec<_> = vfs::moves().into_iter().map(|(verb, ..)| verb).collect();
    assert_eq!(asked, ["rename", "copy"], "a name too long and a flag never reach vfs");
}
