// NONOS Operating System (AGPL-3.0-or-later)
//! The start of the HID transport when the coprocessor says things twice or
//! early: an interface announced again is not enabled again, one ready
//! before STM opens nothing for the others, and no command goes out while
//! another has no answer.

use crate::apple::dchid_event::event;
use crate::apple::dchid_frame::{decode, sub_header};
use crate::apple::dchid_start::*;

fn init(iface: u8, name: &str) -> Vec<u8> {
    let mut d = vec![0xf0, 0, 0, iface];
    d.extend(name.bytes().chain(std::iter::repeat(0)).take(16));
    d.extend([0, 0]);
    d
}

fn feed(s: &mut Start, raw: &[u8]) {
    assert_eq!(s.event(event(raw).unwrap(), raw), Ok(None));
}

/// The next command: what it says.
fn sent(s: &mut Start) -> Option<Vec<u8>> {
    let mut out = [0; 128];
    let n = s.next_command(&mut out)?;
    Some(sub_header(decode(&out[..n]).unwrap().body).unwrap().1.to_vec())
}

#[test]
fn an_interface_announced_again_is_enabled_once() {
    let mut s = Start::default();
    feed(&mut s, &init(1, "stm"));
    feed(&mut s, &init(1, "stm"));
    assert_eq!(sent(&mut s), Some(vec![CMD_ENABLE_INTERFACE, 1]));
    s.timed_out();
    assert!(s.idle(), "one command for the two");
    assert_eq!(s.ifaces[1].unwrap().phase, Phase::Failed);
    feed(&mut s, &init(1, "stm"));
    assert!(s.idle(), "a failed one is not tried for good");
}

#[test]
fn only_stm_ready_lets_the_others_start() {
    let mut s = Start::default();
    feed(&mut s, &init(2, "keyboard"));
    feed(&mut s, &init(3, "multi-touch"));
    feed(&mut s, &[0xf1, 2]);
    feed(&mut s, &[0xf1, 9]);
    assert!(s.idle(), "a keyboard ready early, and one never announced");
    feed(&mut s, &init(1, "stm"));
    assert_eq!(sent(&mut s), Some(vec![CMD_ENABLE_INTERFACE, 1]));
    s.timed_out();
    feed(&mut s, &[0xf1, 1]);
    feed(&mut s, &[0xf1, 1]);
    assert_eq!(sent(&mut s), Some(vec![CMD_ENABLE_INTERFACE, 3]), "the one still waiting");
    s.timed_out();
    assert!(s.idle());
}

#[test]
fn a_queued_command_waits_for_the_answer_of_the_one_out() {
    let mut s = Start::default();
    s.send(3, 0, &[1, 0xa]).unwrap();
    s.send(3, 0, &[2, 0xb]).unwrap();
    assert_eq!(sent(&mut s), Some(vec![1, 0xa]));
    assert_eq!(sent(&mut s), None, "the first is still out");
    s.timed_out();
    assert_eq!(sent(&mut s), Some(vec![2, 0xb]));
}
