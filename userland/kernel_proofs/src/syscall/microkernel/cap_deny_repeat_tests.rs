// NONOS Operating System (AGPL-3.0-or-later)
//! How often a `[CAP-DENY]` line is said in one boot (src/sys/serial/
//! cap_deny_repeat.rs): once, then its count at each power of ten; another
//! caller, peer or kind is a line of its own; and a name that differs by one
//! byte is never taken for a line already said.

#[path = "../../../../../src/sys/serial/cap_deny_line.rs"]
mod cap_deny_line;
#[path = "../../../../../src/sys/serial/cap_deny_repeat.rs"]
mod cap_deny_repeat;

use cap_deny_line::MAX;
use cap_deny_repeat::{Repeats, Said, KEPT};

const QWEN: &[u8] =
    b"[CAP-DENY] pid=37 (net.sockets) lookup tool.qwen: not on its signed peer list";

#[test]
fn a_line_met_in_a_loop_is_said_once_then_counted() {
    let mut r = Repeats::new();
    assert_eq!(r.note(QWEN), Said::First);
    let said: Vec<(u32, Said)> =
        (2..=1000).map(|n| (n, r.note(QWEN))).filter(|(_, s)| *s != Said::Quiet).collect();
    assert_eq!(said, [(10, Said::Again(10)), (100, Said::Again(100)), (1000, Said::Again(1000))]);
}

#[test]
fn another_caller_peer_or_kind_is_its_own_line() {
    let mut r = Repeats::new();
    let lines: [&[u8]; 4] = [
        QWEN,
        b"[CAP-DENY] pid=38 (net.sockets) lookup tool.qwen: not on its signed peer list",
        b"[CAP-DENY] pid=37 (net.sockets) lookup tool.qwem: not on its signed peer list",
        b"[CAP-DENY] pid=37 (net.sockets) ipc to tool.qwen: not on its signed peer list",
    ];
    for line in lines {
        assert_eq!(r.note(line), Said::First, "{}", String::from_utf8_lossy(line));
    }
    for line in lines {
        assert_eq!(r.note(line), Said::Quiet);
    }
}

#[test]
fn a_line_that_is_a_prefix_of_another_is_not_it() {
    let mut r = Repeats::new();
    assert_eq!(r.note(&QWEN[..QWEN.len() - 1]), Said::First);
    assert_eq!(r.note(QWEN), Said::First);
    assert_eq!(r.note(b""), Said::First);
    assert_eq!(r.note(b""), Said::Quiet);
}

#[test]
fn past_what_is_kept_a_new_line_is_always_said() {
    let mut r = Repeats::new();
    let line = |i: usize| format!("[CAP-DENY] pid={i} (x) lookup y: not listed").into_bytes();
    for i in 0..KEPT {
        assert_eq!(r.note(&line(i)), Said::First);
    }
    assert_eq!(r.note(&line(KEPT)), Said::First);
    assert_eq!(r.note(&line(KEPT)), Said::First, "a line not kept is never quieted");
    assert_eq!(r.note(&line(0)), Said::Quiet, "a kept line still counts");
}

#[test]
fn a_full_length_line_is_kept_whole() {
    let mut r = Repeats::new();
    let a = vec![b'a'; MAX];
    let mut b = a.clone();
    b[MAX - 1] = b'b';
    assert_eq!(r.note(&a), Said::First);
    assert_eq!(r.note(&b), Said::First, "the last byte counts");
    assert_eq!(r.note(&a), Said::Quiet);
}

#[test]
fn the_console_counts_before_its_budget() {
    let src = include_str!("../../../../../src/sys/serial/cap_deny.rs");
    let repeat = src.find("REPEATS.lock().note(").expect("each line is counted");
    let budget = src.find("BUDGET.lock().admit(").expect("and budgeted");
    assert!(repeat < budget, "a quiet repeat spends none of the budget");
    assert!(src.contains("({count} times this boot)"));
}
