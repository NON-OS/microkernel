// NONOS Operating System (AGPL-3.0-or-later)
//! History keeps one copy of a line run twice in a row, and once full drops
//! its oldest line for the newest with the rest in order.

use super::super::history::History;

const DEPTH: usize = 32;

#[test]
fn a_line_run_twice_is_kept_once() {
    let mut h = History::new();
    h.push(b"ls");
    h.push(b"ls");
    assert_eq!(h.count(), 1);
    h.push(b"pwd");
    h.push(b"ls");
    assert_eq!(h.count(), 3, "only a repeat of the newest is dropped");
}

#[test]
fn a_full_history_drops_its_oldest_line() {
    let mut h = History::new();
    for i in 0..=DEPTH {
        h.push(format!("cmd {i}").as_bytes());
    }
    assert_eq!(h.count(), DEPTH);
    for i in 0..DEPTH {
        assert_eq!(h.get(i), format!("cmd {}", i + 1).as_bytes(), "slot {i}");
    }
}
