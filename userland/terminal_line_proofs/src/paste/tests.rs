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

use super::paste_clean::{clean, is_bidi, keeps, line_count, plan, Plan};

const MAX: usize = 64;

fn lines(of: &[&str]) -> Plan {
    Plan::Lines(of.iter().map(|l| (*l).into()).collect())
}

#[test]
fn control_characters_are_left_out_and_counted() {
    let (text, dropped) = clean("ls\u{1b}[31m red\u{7}\0 done");
    assert_eq!(text, "ls[31m red done");
    assert_eq!(dropped, 3);
    // Tabs and line ends are kept, every line end one newline.
    assert_eq!(clean("a\tb\r\nc\rd\ne"), ("a\tb\nc\nd\ne".into(), 0));
    assert!(keeps('\t') && keeps('\n') && keeps('é') && keeps(' '));
    assert!(!keeps('\u{7f}') && !keeps('\u{85}') && !keeps('\u{9b}'));
}

#[test]
fn direction_marks_are_left_out() {
    let marks = [
        '\u{061C}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{202B}', '\u{202C}', '\u{202D}',
        '\u{202E}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
    ];
    for m in marks {
        assert!(is_bidi(m) && !keeps(m), "{:04X}", m as u32);
        let pasted = alloc::format!("echo a{m}b");
        assert_eq!(clean(&pasted), ("echo ab".into(), 1), "{:04X}", m as u32);
    }
    // Right-to-left letters themselves are text, and stay.
    assert!(keeps('א') && keeps('ب') && !is_bidi('\u{200D}'));
    // What runs is what was shown: the line reads as it is kept.
    let (p, n) = plan("rm \u{202E}txt.old\u{202C} keep".as_bytes(), MAX);
    assert_eq!((p, n), (Plan::Line("rm txt.old keep".into()), 2));
}

#[test]
fn one_line_goes_on_the_prompt_trimmed() {
    assert_eq!(plan(b"  ls -l  ", MAX), (Plan::Line("ls -l".into()), 0));
    // The newline a copied line brings does not run it.
    assert_eq!(plan(b"ls -l\n", MAX), (Plan::Line("ls -l".into()), 0));
    assert_eq!(plan(b"\r\n\nls -l\r\n\r\n", MAX), (Plan::Line("ls -l".into()), 0));
    assert_eq!(plan(b"a\tb", MAX), (Plan::Line("a b".into()), 0));
    // Longer than the prompt holds: still put on it, where the cut is seen.
    let long = "x".repeat(MAX + 5);
    assert_eq!(plan(long.as_bytes(), MAX), (Plan::Line(long), 0));
}

#[test]
fn many_lines_are_asked_about_blank_ones_left_out() {
    assert_eq!(plan(b"cd /\nls\n", MAX), (lines(&["cd /", "ls"]), 0));
    assert_eq!(plan(b"cd /\r\n\r\n  \t\r\nls\r\npwd", MAX), (lines(&["cd /", "ls", "pwd"]), 0));
    assert_eq!(plan(b"echo a\x1b\nls", MAX), (lines(&["echo a", "ls"]), 1));
}

#[test]
fn a_line_too_long_to_run_stops_the_whole_paste() {
    let long = "y".repeat(MAX + 1);
    let text = alloc::format!("ls\n{long}\npwd");
    assert_eq!(plan(text.as_bytes(), MAX), (Plan::TooLong(2), 0));
    let fits = alloc::format!("ls\n{}\npwd", "y".repeat(MAX));
    assert!(matches!(plan(fits.as_bytes(), MAX).0, Plan::Lines(l) if l.len() == 3));
}

#[test]
fn what_is_not_text_is_refused_and_a_cut_character_dropped() {
    assert_eq!(plan(b"ls\xff\nrm", MAX), (Plan::NotText, 0));
    assert_eq!(plan(b"", MAX), (Plan::Empty, 0));
    assert_eq!(plan(b" \n\t\r\n", MAX), (Plan::Empty, 0));
    assert_eq!(plan(b"\x1b\x07", MAX), (Plan::Empty, 2));
    // The clipboard held more than was read: the half character goes.
    let cut = &"echo é".as_bytes()[..6];
    assert_eq!(plan(cut, MAX), (Plan::Line("echo".into()), 0));
}

#[test]
fn lines_are_counted_as_a_program_would_get_them() {
    assert_eq!(line_count(""), 0);
    assert_eq!(line_count("ls"), 1);
    // The newline a copied line brings makes it no more than one.
    assert_eq!(line_count("ls\n"), 1);
    assert_eq!(line_count("\n  \nls\n\t\n"), 1);
    assert_eq!(line_count("print(1)\nprint(2)\n"), 2);
    assert_eq!(line_count(&clean("a\r\nb\rc").0), 3);
}

/// A whole clipboard entry, 64 KiB of commands, is planned line by line
/// with none cut, the last as whole as the first.
#[test]
fn a_whole_clipboard_of_lines_keeps_every_line() {
    let mut text = String::new();
    let mut n = 0;
    while text.len() + 40 <= 64 * 1024 {
        n += 1;
        text.push_str(&alloc::format!("echo line {n:>6} of a long pasted script\n"));
    }
    let (p, dropped) = plan(text.as_bytes(), MAX);
    assert_eq!(dropped, 0);
    let Plan::Lines(lines) = p else { panic!("lines") };
    assert_eq!(lines.len(), n);
    assert_eq!(lines.last().unwrap(), &alloc::format!("echo line {n:>6} of a long pasted script"));
}
