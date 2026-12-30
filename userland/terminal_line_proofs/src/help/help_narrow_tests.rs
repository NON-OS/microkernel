// NONOS Operating System (AGPL-3.0-or-later)
//! Bare `help` lists every command with one plain line, each row narrow
//! enough to read whole on a 1024 by 768 screen at the largest text size;
//! `help <cmd>` breaks its sentence between words to fit. That NARROW is
//! the columns such a screen holds is drawn in demo_screen_proofs
//! (terminal_help.rs).

use crate::help_layout::GROUPS;
use crate::help_lines::{line_of, LINES, LINE_PAD, NARROW};
use crate::help_rows::bare_help;
use crate::tables::help_usage::table::USAGE;
use crate::wrap_words::wrap_words;

fn listed() -> Vec<&'static [u8]> {
    GROUPS
        .iter()
        .flat_map(|(_, names)| names.split(|&b| b == b' ').filter(|n| !n.is_empty()))
        .collect()
}

#[test]
fn every_command_help_lists_has_one_plain_line_and_no_other_has() {
    let names = listed();
    assert!(names.len() >= 50, "only {} commands listed", names.len());
    let lined: Vec<&[u8]> = LINES.iter().map(|(n, _)| *n).collect();
    assert_eq!(names, lined, "the lines are the commands help lists, in its order");
    for (name, line) in LINES {
        let (n, l) = (String::from_utf8_lossy(name), String::from_utf8_lossy(line));
        assert!(!l.is_empty() && l.is_ascii(), "{n}: {l:?}");
        assert!(l.starts_with(|c: char| c.is_ascii_lowercase()), "{n}: begins in lower case");
        assert!(!l.contains(';') && !l.ends_with('.'), "{n}: one plain line, {l:?}");
        assert!(!l.contains(" -"), "{n}: flags are for help {n}, {l:?}");
        assert!(line_of(name) == Some(*line), "{n}: found by its name");
    }
    assert_eq!(line_of(b"no-such-command"), None);
}

#[test]
fn bare_help_reads_whole_at_the_largest_text_size() {
    let rows = bare_help();
    assert!(rows.len() >= names_and_groups(), "only {} rows", rows.len());
    for row in &rows {
        // The tools row is broken between names on the screen; each name fits.
        if row.starts_with("  ") && row.split_whitespace().count() > 1 && is_tools(row) {
            assert!(row.split_whitespace().all(|w| 2 + w.len() <= NARROW), "{row:?}");
            continue;
        }
        assert!(row.len() <= NARROW, "{} cols at most, {} in {row:?}", NARROW, row.len());
    }
    // Each command's line starts in one column.
    for (name, line) in LINES {
        let row = rows
            .iter()
            .find(|r| {
                r.trim_start().starts_with(&*String::from_utf8_lossy(name))
                    && r.ends_with(&*String::from_utf8_lossy(line))
            })
            .expect("the command's row");
        assert_eq!(row.len() - line.len(), 2 + LINE_PAD, "{row:?}");
    }
}

fn names_and_groups() -> usize {
    listed().len() + GROUPS.len()
}

fn is_tools(row: &str) -> bool {
    let tools = crate::help_rows::help_tables();
    tools.iter().any(|(n, t)| *n == "tools" && t.iter().any(|r| r == row))
}

#[test]
fn a_sentence_breaks_between_words_under_where_it_began() {
    let line = b"  change directory; no argument goes to $HOME, /home/nonos";
    let rows = wrap_words(line, 2, NARROW);
    let rows: Vec<&str> = rows.iter().map(|r| std::str::from_utf8(r).unwrap()).collect();
    assert_eq!(rows, ["  change directory; no argument goes to", "  $HOME, /home/nonos"]);
    // What fits is left as it is, spaces and all.
    assert_eq!(wrap_words(b"  two  spaces", 2, 80), [b"  two  spaces".to_vec()]);
    // A word longer than a line has one to itself, whole.
    let long = wrap_words(b"  a 0123456789abcdef b", 2, 10);
    assert_eq!(long, [b"  a".to_vec(), b"  0123456789abcdef".to_vec(), b"  b".to_vec()]);
    // The usage line hangs under its first argument.
    let usage = wrap_words(b"ls [-l -a -h -1 -R -t -S] [path...]", 3, 20);
    assert_eq!(usage, [b"ls [-l -a -h -1 -R".to_vec(), b"   -t -S] [path...]".to_vec()]);
}

#[test]
fn every_help_page_of_one_command_reads_whole_at_the_largest_text_size() {
    let mut seen = 0;
    for (name, usage, what) in USAGE.iter().flat_map(|g| g.iter()) {
        let n = String::from_utf8_lossy(name);
        let at = usage.iter().position(|&b| b == b' ').map_or(usage.len(), |i| i + 1);
        let what = [&b"  "[..], what].concat();
        for (line, at) in [(usage.to_vec(), at), (what, 2)] {
            let words = |l: &[u8]| -> Vec<Vec<u8>> {
                l.split(|&b| b == b' ').filter(|w| !w.is_empty()).map(<[u8]>::to_vec).collect()
            };
            let rows: Vec<Vec<u8>> = wrap_words(&line, at, NARROW);
            let joined: Vec<Vec<u8>> = rows.iter().flat_map(|r| words(r)).collect();
            assert_eq!(joined, words(&line), "{n}: every word kept, in order");
            for row in &rows {
                assert!(row.len() <= NARROW, "help {n}: {:?}", String::from_utf8_lossy(row));
            }
        }
        seen += 1;
    }
    assert!(seen >= 100, "only {seen} commands");
}

#[test]
fn help_prints_these_rows_and_help_of_one_command_breaks_them_to_fit() {
    let help = include_str!("../../../capsule_terminal/src/command/builtin/help.rs");
    let run =
        &help[help.find("pub fn run(").unwrap()..help.find("pub(super) fn heading(").unwrap()];
    assert!(run.contains("row(out, name, line_of(name).unwrap_or_default(), LINE_PAD);"));
    assert!(run.contains("heading(out, group);") && run.contains("out.writeln(OUTRO);"));
    let one = include_str!("../../../capsule_terminal/src/command/builtin/help_one.rs");
    assert!(one.contains("out.writeln_words(usage, after_name);"));
    assert!(one.contains("out.writeln_words(&[&b\"  \"[..], what].concat(), 2);"));
    assert!(!one.contains("out.writeln(usage)"), "the usage line is broken to fit too");
    let words = include_str!("../../../capsule_terminal/src/command/output/writeln_words.rs");
    assert!(words.contains("let cols = self.sb.vt.cols();"), "to the screen's own width");
    assert!(words.contains("if self.sb.capturing() {"), "a pipe gets the one line");
}

#[test]
fn bare_help_names_the_command_that_opens_an_app() {
    let rows = bare_help();
    let row = rows.iter().find(|r| r.trim_start().starts_with("open ")).expect("an open row");
    assert!(row.contains("files"), "it names an app to open: {row:?}");
    assert!(listed().contains(&&b"open"[..]), "open is in a group");
}
