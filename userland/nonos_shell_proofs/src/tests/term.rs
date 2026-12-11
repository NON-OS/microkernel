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

//! The shell behind a terminal, step by step: what it records, sends and
//! ends with for the keys it is sent.

use crate::kit::Script;
use crate::screen::Screen;
use nonos_shell::session::Who;
use nonos_shell::term::{Step, TermShell};

fn admitted() -> (TermShell, Vec<Step>) {
    let mut t = TermShell::new();
    let who = Who {
        user: b"user".to_vec(),
        role: b"operator".to_vec(),
        subject: [0; 64],
        caps: Vec::new(),
    };
    let mut steps = Vec::new();
    t.admit(who, b"hello\r\n", 0, &mut steps);
    (t, steps)
}

fn keys(t: &mut TermShell, bytes: &[u8]) -> Vec<Step> {
    let mut steps = Vec::new();
    t.input(bytes, 1, &mut Script::default(), &mut steps);
    steps
}

fn holds(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

fn drawn(steps: &[Step]) -> Vec<u8> {
    steps
        .iter()
        .filter_map(|s| match s {
            Step::Output(b) => Some(b.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn the_banner_and_the_probe_come_first_and_the_prompt_after_the_answer() {
    let (mut t, steps) = admitted();
    assert_eq!(steps.len(), 1);
    assert!(drawn(&steps).starts_with(b"hello\r\n"));
    assert!(drawn(&steps).ends_with(b"\x1b[6n"));
    let steps = keys(&mut t, b"\x1b[1;2R");
    let mut s = Screen::new(80, 24);
    s.feed(&drawn(&steps));
    assert_eq!(s.shown(), ["╭─ user@nonos", "╰─Ø"]);
    assert!(s.stray.is_empty());
}

#[test]
fn a_command_is_recorded_whole_before_its_output_and_keys_are_only_drawn() {
    let (mut t, _) = admitted();
    keys(&mut t, b"\x1b[1;2R");
    let typing: Vec<Step> = b"echo hi".iter().flat_map(|k| keys(&mut t, &[*k])).collect();
    assert!(typing.iter().all(|s| matches!(s, Step::Output(_))), "typing only draws");
    let steps = keys(&mut t, b"\r");
    let at = steps.iter().position(|s| *s == Step::Command(b"echo hi".to_vec())).expect("recorded");
    let out = drawn(&steps[at + 1..]);
    assert!(out.starts_with(b"hi\r\n"), "{}", String::from_utf8_lossy(&out));
    assert!(drawn(&steps[..at]).ends_with(b"\r\n"), "the line is ended before the command runs");
}

#[test]
fn output_steps_are_joined_into_one() {
    let (mut t, _) = admitted();
    keys(&mut t, b"\x1b[1;2R");
    let steps = keys(&mut t, b"echo a\r");
    for pair in steps.windows(2) {
        assert!(!matches!(pair, [Step::Output(_), Step::Output(_)]), "{steps:?}");
    }
}

#[test]
fn exit_and_ctrl_d_end_it_and_nothing_follows() {
    let (mut t, _) = admitted();
    keys(&mut t, b"\x1b[1;2R");
    let steps = keys(&mut t, b"exit 3\recho after\r");
    assert_eq!(steps.last(), Some(&Step::Exit(3)));
    assert!(t.ended());
    assert!(keys(&mut t, b"echo more\r").is_empty());
    let (mut t, _) = admitted();
    keys(&mut t, b"\x1b[1;2R");
    let steps = keys(&mut t, b"\x04");
    assert_eq!(steps.last(), Some(&Step::Exit(0)));
}

#[test]
fn lines_typed_before_the_prompt_run_in_turn() {
    let (mut t, _) = admitted();
    let early = keys(&mut t, b"echo one\r");
    assert!(!early.iter().any(|s| matches!(s, Step::Command(_))), "nothing runs before the prompt");
    let steps = keys(&mut t, b"\x1b[1;2R");
    let cmds: Vec<&Step> = steps.iter().filter(|s| matches!(s, Step::Command(_))).collect();
    assert_eq!(cmds, [&Step::Command(b"echo one".to_vec())]);
}

#[test]
fn the_prompt_says_a_failure() {
    let (mut t, _) = admitted();
    keys(&mut t, b"\x1b[1;2R");
    let steps = keys(&mut t, b"false\r");
    let mut s = Screen::new(80, 24);
    s.feed(&drawn(&steps));
    assert!(s.shown().iter().any(|l| l == "╭─ user@nonos  exit 1"), "{:?}", s.shown());
}

#[test]
fn a_line_starting_with_a_space_is_kept_by_neither_history() {
    let (mut t, _) = admitted();
    keys(&mut t, b"\x1b[1;2R");
    keys(&mut t, b" echo private\recho public\r");
    assert_eq!(t.session.history, [b"echo public".to_vec()]);
    let kept: Vec<&[u8]> = t.editor.history().iter().collect();
    assert_eq!(kept, [b"echo public" as &[u8]]);
}

#[test]
fn no_command_output_reaches_the_terminal_as_a_control() {
    use nonos_shell::host::Proc;
    use nonos_shell::term::visible;
    // A process named to take over the terminal of whoever lists it.
    let mut host = Script {
        procs: Some(vec![Proc {
            pid: 7,
            ppid: 1,
            state: 1,
            name: b"\x1b]0;owned\x07\x1b[2J\xe2\x80\xae".to_vec(),
        }]),
        ..Script::default()
    };
    let (mut t, _) = admitted();
    let mut steps = Vec::new();
    t.input(b"\x1b[1;2R", 1, &mut host, &mut steps);
    steps.clear();
    t.input(b"ps\r", 2, &mut host, &mut steps);
    let out = drawn(&steps);
    assert!(!holds(&out, b"\x1b]"), "no OSC");
    assert!(!out.contains(&0x07), "no bell");
    // A name typed with Ctrl-V comes back in the shell's own error line;
    // it is shown escaped, never sent.
    steps.clear();
    t.input(b"x\x16\x1b", 3, &mut host, &mut steps);
    t.tick(100, &mut host, &mut steps);
    t.input(b"]0;t\x16\x07\r", 101, &mut host, &mut steps);
    let out = drawn(&steps);
    let said = String::from_utf8_lossy(&out).into_owned();
    // `;` ends the first command, so two names come back, both escaped.
    let mut screen = Screen::new(80, 40);
    screen.feed(&out);
    let shown = screen.shown();
    assert!(shown.iter().any(|l| l == "x^[]0: command not found"), "{said}");
    assert!(shown.iter().any(|l| l == "t^G: command not found"), "{said}");
    assert!(!holds(&out, b"\x1b]"), "no OSC");
    assert!(!out.contains(&0x07), "no bell");
    assert_eq!(visible(b"a\tb\r\n\x1b[31m\xff", true), "a\tb\r\n^[[31m\u{FFFD}".as_bytes());
    assert_eq!(visible("é".as_bytes(), false), b"?");
}

#[test]
fn command_output_is_coloured_for_the_terminal_and_plain_elsewhere() {
    let (mut t, _) = admitted();
    keys(&mut t, b"\x1b[1;2R");
    let steps = keys(&mut t, b"help\r");
    let out = drawn(&steps);
    // The heading and each name carry their colour, then go back to plain.
    assert!(holds(&out, b"\x1b[0;1;38;5;255mText\x1b[0m"), "{}", String::from_utf8_lossy(&out));
    assert!(holds(&out, b"\x1b[0;38;5;87mseq\x1b[0m"));
    let mut s = Screen::new(80, 200);
    s.feed(&out);
    assert!(s.stray.is_empty(), "{:?}", s.stray);
    assert!(s.shown().iter().any(|l| l == "  seq       print a column of numbers"));
    // The same command into a plain sink is the plain text.
    let mut plain = crate::kit::Lines::default();
    nonos_shell::session::Session::default().run_line(b"help", &mut plain, &mut Script::default());
    assert!(plain.text().contains(&"  seq       print a column of numbers".to_string()));
    assert!(plain.0.iter().all(|l| !l.contains(&0x1b)));
}

#[test]
fn a_coloured_part_is_still_made_safe() {
    let (mut t, _) = admitted();
    keys(&mut t, b"\x1b[1;2R");
    keys(&mut t, b"n\x16");
    let steps = keys(&mut t, b"\x07\r");
    let out = drawn(&steps);
    let mut s = Screen::new(80, 24);
    s.feed(&out);
    assert!(s.stray.is_empty(), "{:?}", s.stray);
    assert!(s.shown().iter().any(|l| l == "n^G: command not found"), "{:?}", s.shown());
}

#[test]
fn clear_still_clears() {
    let (mut t, _) = admitted();
    keys(&mut t, b"\x1b[1;2R");
    let steps = keys(&mut t, b"clear\r");
    assert!(drawn(&steps).windows(7).any(|w| w == b"\x1b[H\x1b[2J"));
}
