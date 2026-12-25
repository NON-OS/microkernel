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

use super::complete_path::{children, extension, offer, split};
use super::resolve::resolve;

/// A vfs listing of the home folder: everything under it, at any depth,
/// with a folder named by what it holds and once as itself.
const HOME: &[&str] = &[
    "/home/nonos/notes.txt",
    "/home/nonos/notebook.md",
    "/home/nonos/docs/",
    "/home/nonos/docs/a.txt",
    "/home/nonos/docs/deep/c.txt",
    "/home/nonos/.profile",
    "/home/nonos/music/song.ogg",
    "/home/nonosX/stray",
];

fn names(dir: &str) -> Vec<String> {
    children(dir.as_bytes(), HOME)
        .into_iter()
        .map(|n| String::from_utf8(n).expect("utf-8"))
        .collect()
}

/// The line after Tab on `typed` in the home folder.
fn tab(typed: &str) -> (String, Vec<String>) {
    let line = typed.as_bytes();
    let start = line.iter().rposition(|&b| b == b' ').map_or(0, |i| i + 1);
    let word = &line[start..];
    let dir = resolve(b"/home/nonos", split(word).0);
    let o = offer(word, &children(&dir, HOME));
    let ext = extension(word, &o.words);
    let shown = if ext.is_empty() && o.words.len() > 1 { o.shown } else { Vec::new() };
    let text = |v: Vec<u8>| String::from_utf8(v).expect("utf-8");
    (format!("{typed}{}", text(ext)), shown.into_iter().map(text).collect())
}

#[test]
fn a_word_splits_at_its_last_slash() {
    assert_eq!(split(b"docs/no"), (&b"docs/"[..], &b"no"[..]));
    assert_eq!(split(b"no"), (&b""[..], &b"no"[..]));
    assert_eq!(split(b"/etc/"), (&b"/etc/"[..], &b""[..]));
    assert_eq!(split(b""), (&b""[..], &b""[..]));
}

#[test]
fn a_folder_offers_its_own_names_once_folders_with_a_slash() {
    assert_eq!(names("/home/nonos"), ["notes.txt", "notebook.md", "docs/", ".profile", "music/"]);
    assert_eq!(names("/home/nonos/"), names("/home/nonos"));
    assert_eq!(names("/home/nonos/docs"), ["a.txt", "deep/"]);
    assert!(names("/home/nonos/none").is_empty());
}

#[test]
fn one_name_that_fits_is_completed_whole() {
    assert_eq!(tab("cat notes.").0, "cat notes.txt ", "a file, with a space after it");
    assert_eq!(tab("cd do").0, "cd docs/", "a folder, with its slash to go on into it");
    assert_eq!(tab("cat docs/").0, "cat docs/", "two names in docs: nothing to add");
    assert_eq!(tab("cat docs/a").0, "cat docs/a.txt ");
    assert_eq!(tab("cat docs/d").0, "cat docs/deep/", "one level at a time, not deep/c.txt");
    assert_eq!(tab("cat mu").0, "cat music/");
}

#[test]
fn names_that_share_a_start_are_completed_that_far_then_shown() {
    assert_eq!(tab("cat no"), ("cat note".into(), vec![]));
    let (line, shown) = tab("cat note");
    assert_eq!(line, "cat note");
    assert_eq!(shown, ["notes.txt", "notebook.md"], "names as in the folder, not whole paths");
}

#[test]
fn an_empty_word_offers_the_working_folder_and_hides_dot_names() {
    let (line, shown) = tab("cat ");
    assert_eq!(line, "cat ", "nothing is added from the path of the folder");
    assert_eq!(shown, ["notes.txt", "notebook.md", "docs/", "music/"]);
    assert_eq!(tab("cat .p").0, "cat .profile ", "a dot name when the word begins with a dot");
    assert_eq!(tab("cat zz").0, "cat zz", "nothing fits: the line stays");
}

#[test]
fn a_word_outside_the_working_folder_looks_where_it_points() {
    assert_eq!(tab("cat ../nonos/notes.").0, "cat ../nonos/notes.txt ");
    assert_eq!(tab("cat /home/nonos/mu").0, "cat /home/nonos/music/");
    assert_eq!(tab("cat ./do").0, "cat ./docs/");
    let (line, _) = tab("cat /home/no");
    assert_eq!(line, "cat /home/nonos", "two folders begin so: nonos and nonosX");
}

/// The Terminal's Tab takes its file names from these, by the folder the
/// word points into.
#[test]
fn the_terminal_completes_paths_through_them() {
    let src = include_str!("../../../capsule_terminal/src/event/on_tab.rs");
    assert!(src.contains("let dir = resolve(state.cwd.as_bytes(), head);"));
    assert!(src.contains("let o = offer(word, &children(&dir, &paths));"));
    assert!(src.contains("let ext = extension(word, &o.words);"));
    assert!(src.contains("state.completions = shown;"));
}
