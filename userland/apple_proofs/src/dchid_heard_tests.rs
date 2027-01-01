// NONOS Operating System (AGPL-3.0-or-later)
//! What is said of the events of MTP: the kind, the interface, a printable
//! name, and how often; a bounded number of times however many come.

use crate::apple::dchid_heard::{Heard, Note};
use crate::dchid_asks_tests::{call, up, PAD};

#[test]
fn the_other_events_are_said_and_do_nothing_however_short() {
    let mut m = up();
    let ready_past_15: &[u8] = &[0xf1, 16];
    for e in [&[0x43, 0, PAD][..], &[0xa2, 0], &[0xa3], &[0x43], &[0x77, 1], ready_past_15] {
        m.event(e);
    }
    let said: Vec<_> = m.said.iter().map(|n| (n.kind, n.iface, n.dropped, n.count)).collect();
    let want = [
        (0x43, Some(PAD), false, 1),
        (0xa2, None, false, 1),
        (0xa3, None, false, 1),
        (0x43, None, false, 2),
        (0x77, None, false, 1),
        (0xf1, Some(16), true, 1),
    ];
    assert_eq!((said, m.take_sent().len()), (want.to_vec(), 0));
}

#[test]
fn a_kind_is_said_at_each_power_of_two_and_a_name_only_when_printable() {
    let mut h = Heard::default();
    let said = |h: &mut Heard, e: &[u8], n| (0..n).filter_map(|_| h.event(e, false)).count();
    assert_eq!(said(&mut h, &[0x43, 0, 1], 1000), 10);
    assert_eq!((0..1000).filter_map(|i| h.event(&[0xc0 | i as u8 & 15], false)).count(), 10);
    assert_eq!(said(&mut h, &[0xf0, 0, 0, 1], 9) + said(&mut h, &[0xf1, 1], 9), 0);
    let name = |at: usize, b: u8| {
        let mut e = call(PAD, 0, &[]);
        e[at] = b;
        Heard::default().event(&e, false).and_then(|n: Note| n.name)
    };
    assert_eq!(name(4, b'F'), Some(*b"Fn-name\0"));
    assert_eq!([name(5, 0x1b), name(5, 0), name(4, 0), name(6, 0x80)], [None; 4]);
}
