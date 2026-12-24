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

//! Commands a driver sends an interface of its own: each interface has its
//! own sequence, an answer closes a command only when it comes from that
//! interface, and what it carried is kept once, cut to what is kept.

use crate::apple::dchid_event::event;
use crate::apple::dchid_frame::{decode, sub_header, Packet, CHANNEL_CMD};
use crate::apple::dchid_start::*;

/// The next command sent: interface, sequence, flags and message.
pub(super) fn sent(s: &mut Start) -> Option<(u8, u8, u8, Vec<u8>)> {
    let mut out = [0u8; 128];
    let n = s.next_command(&mut out)?;
    let p = decode(&out[..n]).unwrap();
    let (flags, msg, _) = sub_header(p.body).unwrap();
    assert_eq!(p.channel, CHANNEL_CMD);
    Some((p.iface, p.seq, flags, msg.to_vec()))
}

/// An answer of `iface` carrying `data`.
pub(super) fn answer(
    s: &mut Start,
    iface: u8,
    seq: u8,
    flags: u8,
    data: &[u8],
    retcode: u32,
) -> Option<u32> {
    let mut body = vec![flags, 0];
    body.extend((data.len() as u16).to_le_bytes());
    body.extend(retcode.to_le_bytes());
    body.extend(data);
    s.reply(Packet { channel: CHANNEL_CMD, seq, iface, body: &body })
}

/// What an interface says when it announces itself, asking for `gpio`.
pub(super) fn init(iface: u8, name: &str, gpio: Option<u16>) -> Vec<u8> {
    let mut d = vec![0xf0, 0, 0, iface];
    let mut n = [0u8; 16];
    n[..name.len()].copy_from_slice(name.as_bytes());
    d.extend(n);
    d.extend([0, 0]);
    if let Some(id) = gpio {
        d.extend([1, 0, 36, 0, 0, 0]);
        d.extend(id.to_le_bytes());
        d.extend([0u8; 32]);
    }
    d
}

pub(super) fn feed(s: &mut Start, raw: &[u8]) {
    assert_eq!(s.event(event(raw).unwrap(), raw), Ok(None));
}

#[test]
fn an_answer_closes_a_command_only_when_it_comes_from_its_interface() {
    let mut s = Start::default();
    s.send(3, FEATURE_GET, &[0xd9]).unwrap();
    assert!(!s.idle());
    assert_eq!(sent(&mut s), Some((3, 0, FEATURE_GET, vec![0xd9])));
    assert_eq!(answer(&mut s, 0, 0, FEATURE_GET, &[0xd9, 1], 0), None, "of interface 0");
    assert_eq!(answer(&mut s, 3, 1, FEATURE_GET, &[0xd9, 1], 0), None, "of another sequence");
    assert_eq!(answer(&mut s, 3, 0, COMM_FLAGS, &[0xd9, 1], 0), None, "of a report set");
    assert_eq!(answer(&mut s, 3, 0, FEATURE_GET, &[0xda, 1], 0), None, "of another report");
    assert_eq!(answer(&mut s, 3, 0, FEATURE_GET, &[], 0), None, "of no report");
    assert_eq!(s.answered(), None);
    assert_eq!(answer(&mut s, 3, 0, FEATURE_GET, &[0xd9, 1], 0), Some(0));
    assert!(s.idle());
    let a = s.answered().unwrap();
    assert_eq!((a.ok, a.bytes()), (true, &[0xd9, 1][..]));
    assert_eq!(s.answered(), None, "said once");
}

#[test]
fn each_interface_counts_its_own_sequence() {
    let mut s = Start::default();
    for want in 0..3 {
        s.send(3, FEATURE_GET, &[0xd9]).unwrap();
        assert_eq!(sent(&mut s).map(|c| (c.0, c.1)), Some((3, want)));
        s.timed_out();
    }
    s.send(0, COMM_FLAGS, &[0x40, 1, 3, 0]).unwrap();
    assert_eq!(sent(&mut s), Some((0, 0, COMM_FLAGS, vec![0x40, 1, 3, 0])));
}

#[test]
fn a_long_answer_is_cut_and_a_failed_or_lost_one_says_so() {
    let mut s = Start::default();
    let mut ask = |retcode| {
        s.send(3, FEATURE_GET, &[0xd9]).unwrap();
        let seq = sent(&mut s).unwrap().1;
        match retcode {
            Some(r) => assert_eq!(answer(&mut s, 3, seq, FEATURE_GET, &[0xd9; 300], r), Some(r)),
            None => s.timed_out(),
        }
        s.answered().map(|a| (a.ok, a.bytes().len())).unwrap()
    };
    assert_eq!(ask(Some(0)), (true, ANSWER_MAX));
    assert_eq!(ask(Some(5)), (false, ANSWER_MAX));
    assert_eq!(ask(None), (false, 0));
}

#[test]
fn what_the_transport_sends_itself_is_never_a_drivers_answer() {
    let mut s = Start::default();
    feed(&mut s, &init(1, "stm", None));
    let c = sent(&mut s).unwrap();
    assert_eq!(answer(&mut s, 0, c.1, COMM_FLAGS, &[CMD_ENABLE_INTERFACE], 0), Some(0));
    assert_eq!(s.answered(), None);
    feed(&mut s, &[0xa0, 1, 7, 0, 3]);
    let c = sent(&mut s).unwrap();
    assert_eq!(c.3[0], CMD_ACK_GPIO_CMD);
    assert_eq!(answer(&mut s, 0, c.1, COMM_FLAGS, &[CMD_ACK_GPIO_CMD], 0), Some(0));
    assert_eq!(s.answered(), None);
    s.send(3, FEATURE_GET, &[0xd9]).unwrap();
    sent(&mut s);
    s.timed_out();
    s.send(3, FEATURE_GET, &[0xda]).unwrap();
    assert_eq!(s.answered(), None, "an answer not asked for is dropped by the next command");
}

#[test]
fn an_interface_ready_before_its_enable_is_answered_stays_ready() {
    let mut s = Start::default();
    feed(&mut s, &init(1, "stm", None));
    let c = sent(&mut s).unwrap();
    feed(&mut s, &[0xf1, 1]);
    answer(&mut s, 0, c.1, COMM_FLAGS, &[CMD_ENABLE_INTERFACE], 0).unwrap();
    assert_eq!(s.ifaces[1].unwrap().phase, Phase::Ready);
}
