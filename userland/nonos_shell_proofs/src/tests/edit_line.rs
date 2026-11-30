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

//! Editing: what each key does to the line, the history, the cuts and the
//! undo steps, and the lines that come out.

use crate::edit_kit::Term;
use nonos_shell::edit::buffer::{Buffer, MAX_BUF};
use nonos_shell::edit::join::{join, whole, Whole};
use nonos_shell::edit::Event;
use nonos_shell::session::Session;

fn term() -> Term {
    let mut t = Term::new(80, 24);
    t.read();
    t
}

/// Type `s`, press Enter, and give the line that came out.
fn run(t: &mut Term, s: &str) -> Vec<String> {
    t.typed(s).typed("\r");
    let got = t.lines();
    t.read();
    got
}

#[test]
fn a_typed_line_comes_out_on_enter() {
    let mut t = term();
    assert_eq!(run(&mut t, "echo hi"), ["echo hi"]);
    assert_eq!(run(&mut t, "echo a; echo b"), ["echo a; echo b"]);
}

#[test]
fn moving_and_inserting_in_the_middle() {
    let mut t = term();
    t.typed("eco hi").typed("\x1b[D\x1b[D\x1b[D\x1b[D").typed("h");
    t.typed("\x01").typed("[").typed("\x05").typed("]");
    assert_eq!(t.ed.line(), b"[echo hi]");
}

#[test]
fn word_moves_and_cuts() {
    let mut t = term();
    t.typed("echo alpha beta.gamma");
    t.typed("\x1bb");
    assert_eq!(t.ed.line(), b"echo alpha beta.gamma");
    t.typed("\x1b\x7f"); // Alt-Backspace cuts "beta."
    assert_eq!(t.ed.line(), b"echo alpha gamma");
    t.typed("\x17"); // Ctrl-W cuts "alpha "
    assert_eq!(t.ed.line(), b"echo gamma");
    t.typed("\x19"); // Ctrl-Y puts back both cuts, joined
    assert_eq!(t.ed.line(), b"echo alpha beta.gamma");
}

#[test]
fn kill_to_either_end_and_yank_pop() {
    let mut t = term();
    t.typed("one two three").typed("\x1bb").typed("\x0b"); // Ctrl-K
    assert_eq!(t.ed.line(), b"one two ");
    t.typed("\x01").typed("\x1bf").typed("\x15"); // Ctrl-U from after "one"
    assert_eq!(t.ed.line(), b" two ");
    t.typed("\x05").typed("\x19"); // yank newest: "one"
    assert_eq!(t.ed.line(), b" two one");
    t.typed("\x1by"); // Alt-Y: the cut before
    assert_eq!(t.ed.line(), b" two three");
}

#[test]
fn undo_takes_back_a_word_and_redo_puts_it_back() {
    let mut t = term();
    t.typed("echo hello world");
    t.typed("\x1f");
    assert_eq!(t.ed.line(), b"echo hello ");
    t.typed("\x1f");
    assert_eq!(t.ed.line(), b"echo hello");
    t.typed("\x1b/");
    assert_eq!(t.ed.line(), b"echo hello ");
    t.typed("\x17\x1f");
    assert_eq!(t.ed.line(), b"echo hello ");
}

#[test]
fn transpose_and_case() {
    let mut t = term();
    t.typed("ehco").typed("\x1b[D\x1b[D").typed("\x14");
    assert_eq!(t.ed.line(), b"echo");
    t.typed("\x05\x15").typed("make it loud").typed("\x01").typed("\x1bc\x1bu\x1bl");
    assert_eq!(t.ed.line(), b"Make IT loud");
}

#[test]
fn delete_and_backspace_take_a_character_with_its_marks() {
    let mut t = term();
    t.typed("ae\u{301}b").typed("\x1b[D").typed("\x7f");
    assert_eq!(t.ed.line(), b"ab");
    t.typed("\x01\x04");
    assert_eq!(t.ed.line(), b"b");
}

#[test]
fn ctrl_d_on_an_empty_line_ends_the_input() {
    let mut t = term();
    t.typed("x\x04");
    assert!(t.events.is_empty(), "Ctrl-D with text deletes forward");
    t.typed("\x7f\x04");
    assert_eq!(t.events, [Event::Eof]);
    assert!(!t.ed.is_reading());
}

#[test]
fn commands_over_several_lines() {
    let mut t = term();
    t.typed("if true\r");
    assert!(t.lines().is_empty(), "an open block takes another line");
    t.typed("then echo yes\r").typed("fi\r");
    let lines = t.lines();
    assert_eq!(lines, ["if true; then echo yes; fi"]);
    let mut s = Session::default();
    let mut out = crate::kit::Lines::default();
    s.run_line(lines[0].as_bytes(), &mut out, &mut crate::kit::Script::default());
    assert_eq!(out.text(), ["yes"]);
}

#[test]
fn open_quotes_pipes_and_backslashes_continue_the_line() {
    assert_eq!(whole(b"echo 'a"), Whole::OpenQuote);
    assert_eq!(whole(b"echo a |"), Whole::Continues);
    assert_eq!(whole(b"echo a &&  "), Whole::Continues);
    assert_eq!(whole(b"echo a ||"), Whole::Continues);
    assert_eq!(whole(b"echo a \\"), Whole::Continues);
    assert_eq!(whole(b"for x in a b; do"), Whole::OpenBlock);
    assert_eq!(whole(b"echo 'a\nb'"), Whole::Yes);
    assert_eq!(whole(b"fi"), Whole::Yes, "the shell refuses it with its own reason");
    assert_eq!(join(b"echo a |\ngrep a"), b"echo a | grep a");
    assert_eq!(join(b"echo a &&\necho b"), b"echo a && echo b");
    assert_eq!(join(b"echo a\necho b"), b"echo a; echo b");
    assert_eq!(join(b"echo lo\\\nng"), b"echo long");
    assert_eq!(join(b"echo 'a\nb'"), b"echo 'a\nb'");
    assert_eq!(join(b"for x in a b; do\necho $x\ndone"), b"for x in a b; do echo $x; done");
    let mut t = term();
    t.typed("echo 'one\r").typed("two'\r");
    assert_eq!(t.lines(), ["echo 'one\ntwo'"]);
}

#[test]
fn alt_enter_starts_a_line_in_a_whole_command() {
    let mut t = term();
    t.typed("echo a\x1b\recho b\r");
    assert_eq!(t.lines(), ["echo a; echo b"]);
}

#[test]
fn up_and_down_walk_the_history_matching_what_was_typed() {
    let mut t = term();
    for l in ["echo one", "hash x", "echo two"] {
        run(&mut t, l);
    }
    t.typed("\x1b[A");
    assert_eq!(t.ed.line(), b"echo two");
    t.typed("\x1b[A\x1b[A");
    assert_eq!(t.ed.line(), b"echo one");
    t.typed("\x1b[A");
    assert_eq!(t.ed.line(), b"echo one", "nothing older");
    t.typed("\x1b[B\x1b[B\x1b[B");
    assert_eq!(t.ed.line(), b"", "past the newest, the line as it was");
    t.typed("ec").typed("\x10");
    assert_eq!(t.ed.line(), b"echo two");
    t.typed("\x10");
    assert_eq!(t.ed.line(), b"echo one", "hash x does not start with ec");
    t.typed("\x0e\x0e");
    assert_eq!(t.ed.line(), b"ec");
}

#[test]
fn up_and_down_move_between_text_lines_first() {
    let mut t = term();
    run(&mut t, "echo old");
    t.typed("echo a\x1b\recho bb").typed("\x1b[A");
    assert_eq!(t.ed.line(), b"echo a\necho bb");
    t.typed("X");
    assert_eq!(t.ed.line(), b"echo aX\necho bb");
}

#[test]
fn the_history_keeps_no_line_starting_with_a_space_and_no_repeats() {
    let mut t = term();
    run(&mut t, "echo a");
    run(&mut t, " echo secret");
    run(&mut t, "echo b");
    run(&mut t, "echo a");
    let kept: Vec<&[u8]> = t.ed.history().iter().collect();
    assert_eq!(kept, [b"echo b" as &[u8], b"echo a"]);
}

#[test]
fn the_suggestion_is_taken_whole_or_a_word_at_a_time() {
    let mut t = term();
    run(&mut t, "echo hello wide world");
    t.typed("echo h");
    assert!(t.shown().iter().any(|l| l.ends_with("echo hello wide world")), "{:?}", t.shown());
    t.typed("\x1bf");
    assert_eq!(t.ed.line(), b"echo hello");
    t.typed("\x1b[C");
    assert_eq!(t.ed.line(), b"echo hello wide world");
}

#[test]
fn alt_dot_puts_in_the_last_word_and_again_the_one_before() {
    let mut t = term();
    run(&mut t, "echo first.txt");
    run(&mut t, "echo second.txt");
    t.typed("hash ").typed("\x1b.");
    assert_eq!(t.ed.line(), b"hash second.txt");
    t.typed("\x1b.");
    assert_eq!(t.ed.line(), b"hash first.txt");
}

#[test]
fn ctrl_r_finds_runs_and_gives_up() {
    let mut t = term();
    for l in ["echo apple", "hash pear", "echo apricot"] {
        run(&mut t, l);
    }
    t.typed("draft").typed("\x12ap");
    assert_eq!(t.ed.line(), b"echo apricot");
    assert!(t.shown().iter().any(|l| l == "search: ap"), "{:?}", t.shown());
    t.typed("\x12");
    assert_eq!(t.ed.line(), b"echo apple");
    t.typed("\x07");
    assert_eq!(t.ed.line(), b"draft", "Ctrl-G puts the line back");
    t.typed("\x12pea\r");
    assert_eq!(t.lines(), ["hash pear"]);
}

#[test]
fn ctrl_r_with_no_match_says_so() {
    let mut t = term();
    run(&mut t, "echo a");
    t.typed("\x12zzz");
    assert!(t.shown().iter().any(|l| l == "search: zzz  (no match)"), "{:?}", t.shown());
}

#[test]
fn ctrl_c_gives_up_the_line_and_starts_another() {
    let mut t = term();
    t.typed("echo never").typed("\x03");
    assert!(t.events.is_empty());
    assert!(t.ed.is_reading());
    assert_eq!(t.ed.line(), b"");
    assert!(t.shown().iter().any(|l| l.ends_with("echo never^C")), "{:?}", t.shown());
}

#[test]
fn keys_typed_while_a_command_runs_wait_for_the_prompt() {
    let mut t = term();
    t.typed("echo a\r");
    assert_eq!(t.lines(), ["echo a"]);
    t.typed("echo b\r");
    assert!(t.lines().is_empty());
    t.read();
    assert_eq!(t.lines(), ["echo b"]);
}

#[test]
fn ctrl_c_while_a_command_runs_interrupts_it_and_drops_what_was_typed() {
    let mut t = term();
    t.typed("echo a\r");
    t.lines();
    t.typed("rm x").typed("\x03").typed("\x1a");
    assert_eq!(t.events, [Event::Interrupt, Event::Suspend]);
    t.events.clear();
    t.read();
    assert_eq!(t.ed.line(), b"");
}

#[test]
fn a_secret_is_not_shown_kept_cut_or_suggested() {
    let mut t = Term::new(80, 24);
    let mut out = Vec::new();
    t.ed.read_secret(b"passphrase: ", &t.cat, &mut out);
    t.screen.feed(&out);
    t.typed("hunter2\x15").typed("s3cret\r");
    assert_eq!(t.lines(), ["s3cret"]);
    assert!(
        t.shown().iter().all(|l| !l.contains("s3cret") && !l.contains("hunter2")),
        "{:?}",
        t.shown()
    );
    assert!(t.shown().iter().any(|l| l == "passphrase:"));
    assert_eq!(t.ed.history().len(), 0);
    t.read();
    t.typed("\x19\x1f\x1b[A\x12s3");
    assert_eq!(t.ed.line(), b"", "no cut, undo step or history entry holds it");
}

#[test]
fn ctrl_c_gives_up_a_secret() {
    let mut t = Term::new(80, 24);
    let mut out = Vec::new();
    t.ed.read_secret(b"passphrase: ", &t.cat, &mut out);
    t.typed("abc\x03");
    assert_eq!(t.events, [Event::Interrupt]);
    assert!(!t.ed.is_reading());
}

#[test]
fn ctrl_v_puts_in_a_control_character_shown_escaped() {
    let mut t = term();
    t.typed("echo \x16\x07x");
    assert_eq!(t.ed.line(), b"echo \x07x");
    assert!(t.shown().iter().any(|l| l.ends_with("echo ^Gx")), "{:?}", t.shown());
}

#[test]
fn a_paste_goes_in_as_text_and_runs_only_on_enter() {
    let mut t = term();
    t.typed("\x1b[200~echo a\r\necho b\x1b[201~");
    assert!(t.lines().is_empty());
    assert_eq!(t.ed.line(), b"echo a\necho b");
    t.typed("\r");
    assert_eq!(t.lines(), ["echo a; echo b"]);
}

#[test]
fn the_line_is_held_to_its_bound() {
    let mut b = Buffer::default();
    let big = "é".repeat(MAX_BUF);
    assert!(!b.insert(&big));
    assert_eq!(b.len(), MAX_BUF);
    assert!(std::str::from_utf8(b.as_bytes()).is_ok());
    let mut t = term();
    let mut paste = b"\x1b[200~".to_vec();
    paste.extend(std::iter::repeat_n(b'x', MAX_BUF * 3));
    paste.extend_from_slice(b"\x1b[201~");
    t.send(&paste);
    assert_eq!(t.ed.line().len(), MAX_BUF);
}

#[test]
fn a_run_line_is_the_session_language() {
    // What the editor hands over is a line the shared session runs.
    let mut t = term();
    let got = run(&mut t, "if true\nthen\necho ok\nfi");
    let mut s = Session::default();
    let mut out = crate::kit::Lines::default();
    s.run_line(got[0].as_bytes(), &mut out, &mut crate::kit::Script::default());
    assert_eq!(out.text(), ["ok"]);
}

#[test]
fn ctrl_d_while_a_command_runs_is_the_end_of_its_input() {
    let mut t = term();
    t.typed("echo a\r");
    t.lines();
    t.typed("ab").typed("\x04").typed("c");
    assert_eq!(t.events, [Event::EndOfInput], "reported at once, not held");
    t.events.clear();
    t.read();
    assert_eq!(t.ed.line(), b"abc", "the other keys are kept, Ctrl-D is not");
    t.typed("\x01\x04");
    assert_eq!(t.ed.line(), b"bc", "while reading, Ctrl-D still deletes");
}
