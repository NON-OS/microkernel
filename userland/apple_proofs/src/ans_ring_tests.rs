// NONOS Operating System (AGPL-3.0-or-later)
//! The rings of the ANS over many commands: the phase flips on every wrap, an
//! old completion is never taken for a new one, any order of completion
//! gives each buffer back once, the status comes through, a read past the end
//! is refused as it is sent, and deadlines hold however busy the ring is.

use crate::ans_model::Dev;
use crate::ans_queue_tests::{read, rig};
use crate::ans_read_tests::{buffer, namespace};
use crate::apple::ans_queue::{Fault, SendError};
use crate::apple::ans_read::Beyond;

#[test]
fn a_thousand_commands_wrap_the_ring_with_none_lost_or_seen_twice() {
    let (m, mut q, r) = rig();
    let mut done = 0;
    for round in 0..300 {
        for _ in 0..=round % 5 {
            read(&m, &mut q, &r, 99).unwrap();
        }
        // Out of order: the first goes to the back.
        m.waiting.borrow_mut().rotate_left(1);
        while m.finish_one() {
            let d = q.poll(&Dev(&m), 1).unwrap().unwrap();
            assert_eq!((d.status, d.buffer), (0, Some(buffer(1))));
            done += 1;
            assert_eq!(q.poll(&Dev(&m), 1), Ok(None), "after {done}");
        }
        assert_eq!((q.out(), m.tcbs.borrow().len()), (0, 0));
    }
    assert_eq!(done, 900);
}

#[test]
fn a_failed_command_says_its_status() {
    let (m, mut q, r) = rig();
    read(&m, &mut q, &r, 99).unwrap();
    m.complete(false, 2, 0x4281);
    assert_eq!(q.poll(&Dev(&m), 1).unwrap().unwrap().status, 0x4281);
}

#[test]
fn a_command_past_its_deadline_stops_the_rings_and_keeps_its_buffer() {
    let (m, mut q, r) = rig();
    read(&m, &mut q, &r, 10).unwrap();
    assert_eq!(q.poll(&Dev(&m), 9), Ok(None));
    assert_eq!(q.poll(&Dev(&m), 10), Err(Fault::Timeout(2)));
    assert!(m.finish_one());
    assert_eq!(q.poll(&Dev(&m), 11), Err(Fault::Timeout(2)), "too late to count");
    assert_eq!(q.out(), 1);
    // Done in time but looked at late: it counts.
    let (m, mut q, r) = rig();
    read(&m, &mut q, &r, 10).unwrap();
    m.finish_one();
    assert!(q.poll(&Dev(&m), 50).unwrap().is_some());
}

#[test]
fn a_busy_ring_does_not_hide_a_command_past_its_deadline() {
    let (m, mut q, r) = rig();
    read(&m, &mut q, &r, 10).unwrap();
    m.waiting.borrow_mut().clear();
    for n in 0..200 {
        read(&m, &mut q, &r, 999).unwrap();
        m.finish_one();
        if let Err(f) = q.poll(&Dev(&m), 20) {
            assert_eq!((f, n), (Fault::Timeout(2), 64));
            return;
        }
    }
    panic!("never found");
}

#[test]
fn a_read_made_for_a_larger_namespace_is_not_sent() {
    let (m, mut q, r) = rig();
    let c = namespace(5000).read(1000, buffer(1)).unwrap();
    let (e, c) = q.submit(&Dev(&m), &r, c, 9).unwrap_err();
    assert_eq!(e, SendError::Refused(Beyond));
    assert!(m.log.borrow().is_empty() && m.mem.borrow().is_empty(), "nothing written at all");
    assert!(namespace(5000).admits(&c).is_ok(), "the read is handed back whole");
}
