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

//! Tab completion and its menu: what is offered where, what goes in, and
//! how the menu walks, keeps and gives back.

use crate::edit_kit::{Cat, Term};
use nonos_shell::edit::catalog::{best, fit, Entry, Fit, Kind};
use nonos_shell::edit::complete::{candidates, context, What};
use nonos_shell::edit::Catalog;

fn term() -> Term {
    let mut t = Term::new(80, 24);
    t.read();
    t
}

fn names(cat: &dyn Catalog, line: &str) -> Vec<String> {
    let ctx = context(line.as_bytes(), line.len());
    candidates(&ctx, cat).iter().map(|e| String::from_utf8_lossy(&e.name).into_owned()).collect()
}

#[test]
fn the_word_s_place_decides_what_is_offered() {
    let cat = Cat::usual();
    assert_eq!(names(&cat, "ec"), ["echo"]);
    assert_eq!(names(&cat, "echo x; he"), ["help"]);
    assert_eq!(names(&cat, "echo x | gr"), ["grep"]);
    assert!(names(&cat, "gr").is_empty(), "a filter only after |");
    assert_eq!(names(&cat, "hash --sha"), ["--sha256", "--sha512"]);
    assert_eq!(names(&cat, "echo note"), ["notebook/", "notes.txt"]);
    assert_eq!(names(&cat, "echo x > no"), ["notebook/", "notes.txt"]);
    assert_eq!(names(&cat, "echo notebook/"), ["notebook/a.md"]);
    assert_eq!(names(&cat, "echo $HO"), ["HOME", "HOST"]);
    assert_eq!(names(&cat, "calc"), ["calculator"]);
    assert_eq!(context(b"if tr", 5).what, What::Command);
    assert_eq!(context(b"for x in a", 10).what, What::Argument);
}

#[test]
fn hidden_files_only_when_asked() {
    let cat = Cat::usual();
    assert!(!names(&cat, "echo ").contains(&".hidden".to_string()));
    assert_eq!(names(&cat, "echo ."), [".hidden"]);
}

#[test]
fn a_host_without_files_offers_none() {
    let cat = Cat { has_files: false, ..Cat::usual() };
    assert!(names(&cat, "echo note").is_empty());
}

#[test]
fn the_best_fit_wins() {
    assert_eq!(fit(b"echo", b"ec"), Some(Fit::Prefix));
    assert_eq!(fit(b"Echo", b"ec"), Some(Fit::PrefixAnyCase));
    assert_eq!(fit(b"image-viewer", b"view"), Some(Fit::Within));
    assert_eq!(fit(b"echo", b"x"), None);
    let all = vec![
        Entry::new(b"local", Kind::Builtin, b""),
        Entry::new(b"calc", Kind::App, b""),
        Entry::new(b"calc", Kind::Builtin, b""),
    ];
    let got = best(all, b"cal");
    assert_eq!(got.len(), 1, "prefix beats within, repeats go");
    assert_eq!(got[0].kind, Kind::Builtin, "the shell's own name first");
    assert_eq!(names(&Cat::usual(), "view"), ["image-viewer"]);
}

#[test]
fn one_candidate_goes_in_whole() {
    let mut t = term();
    t.typed("ec\t");
    assert_eq!(t.ed.line(), b"echo ");
    t.typed("notes\t");
    assert_eq!(t.ed.line(), b"echo notes.txt ");
    t.typed("src\t");
    assert_eq!(t.ed.line(), b"echo notes.txt src/", "a directory stays open");
    t.typed("\t");
    assert_eq!(t.ed.line(), b"echo notes.txt src/main.rs ");
}

#[test]
fn a_name_needing_quotes_gets_them() {
    let mut t = term();
    t.typed("echo my\t");
    assert_eq!(t.ed.line(), b"echo 'my file' ");
    let mut t = term();
    t.typed("echo 'my\t");
    assert_eq!(t.ed.line(), b"echo 'my file' ");
}

#[test]
fn a_shared_start_goes_in_then_the_menu_opens() {
    let mut t = term();
    t.typed("h\t");
    assert_eq!(t.ed.line(), b"h", "hash, help, history share only h");
    let shown = t.shown();
    assert!(
        shown.iter().any(|l| l.starts_with("hash ") && l.contains("digest a file")),
        "{shown:?}"
    );
    assert!(shown.iter().any(|l| l.starts_with("history")), "{shown:?}");
    let mut t = term();
    t.typed("hash --sha\t");
    assert_eq!(t.ed.line(), b"hash --sha", "--sha256 and --sha512 share --sha");
    t.typed("2\t");
    assert_eq!(t.ed.line(), b"hash --sha256 ");
}

#[test]
fn the_menu_walks_keeps_and_gives_back() {
    let mut t = term();
    t.typed("h\t\t");
    assert_eq!(t.ed.line(), b"hash");
    t.typed("\t");
    assert_eq!(t.ed.line(), b"help");
    t.typed("\x1b[Z");
    assert_eq!(t.ed.line(), b"hash");
    t.typed("\x1b[Z");
    assert_eq!(t.ed.line(), b"history", "back from the first wraps");
    t.typed("\r");
    assert_eq!(t.ed.line(), b"history ");
    assert!(t.lines().is_empty(), "Enter keeps the entry, it does not run it");
    let mut t = term();
    t.typed("h\t\t\t").typed("\x07");
    assert_eq!(t.ed.line(), b"h", "Ctrl-G gives back what was typed");
    let mut t = term();
    t.typed("h\t\t").typed(" x");
    assert_eq!(t.ed.line(), b"hash x", "a key keeps the entry and goes on");
    t.typed("\x1f\x1f");
    assert_eq!(t.ed.line(), b"hash", "undo takes back the typing first");
    t.typed("\x1f");
    assert_eq!(t.ed.line(), b"h", "then the completion");
}

#[test]
fn a_menu_too_long_for_the_screen_scrolls_and_says_where() {
    let mut cat = Cat::usual();
    for i in 0..40 {
        cat.commands.push((
            format!("zz{i:02}").into_bytes(),
            Kind::Builtin,
            b"one of many".to_vec(),
        ));
    }
    let mut t = Term::new(80, 12);
    t.cat = cat;
    t.read();
    t.typed("zz\t\t");
    let shown = t.shown();
    assert!(shown.last().is_some_and(|l| l.starts_with("rows 1-")), "{shown:?}");
    for _ in 0..30 {
        t.typed("\t");
    }
    assert_eq!(t.ed.line(), b"zz30");
    let shown = t.shown();
    assert!(shown.iter().any(|l| l.starts_with("zz30")), "{shown:?}");
    assert!(shown.len() <= 12, "{shown:?}");
}

#[test]
fn a_grid_menu_without_descriptions() {
    let mut cat = Cat::usual();
    for i in 0..12 {
        cat.commands.push((format!("yy{i:02}").into_bytes(), Kind::Builtin, Vec::new()));
    }
    let mut t = Term::new(40, 24);
    t.cat = cat;
    t.read();
    t.typed("yy\t");
    let shown = t.shown();
    assert!(shown.iter().any(|l| l.starts_with("yy00") && l.contains("yy0")), "{shown:?}");
    t.typed("\t\x1b[C");
    assert!(t.ed.line() != b"yy00", "Right moves a column");
}
