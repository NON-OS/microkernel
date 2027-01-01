// NONOS Operating System (AGPL-3.0-or-later)
//! The start of the HID transport: each interface is enabled as soon as it is
//! announced whole, in the order they come; commands go one at a time as feature report sets on interface 0, each closed only by a reply
//! of its sequence, flags and first byte, or by a timeout, and the
//! sequence moves on either way; a GPIO command for the GPIO the interface
//! asked for is pulsed and acknowledged with 0, any other refused.

use crate::apple::dchid_event::{event, Event};
use crate::apple::dchid_frame::{decode, sub_header, Packet, CHANNEL_CMD};
use crate::apple::dchid_start::*;

fn init(iface: u8, name: &str, more: bool, gpio: Option<u16>) -> Vec<u8> {
    let mut d = vec![0xf0, 0, 0, iface];
    let mut n = [0u8; 16];
    n[..name.len()].copy_from_slice(name.as_bytes());
    d.extend(n);
    d.extend([more as u8, 0]);
    if let Some(id) = gpio {
        d.extend([1, 0, 36, 0, 0, 0]);
        d.extend(id.to_le_bytes());
        d.extend([0u8; 32]);
    }
    d
}

fn feed(s: &mut Start, raw: &[u8]) -> Option<Action> {
    let e: Event = event(raw).unwrap();
    s.event(e, raw).unwrap()
}

/// The next command sent: its sequence and message.
fn sent(s: &mut Start) -> Option<(u8, Vec<u8>)> {
    let mut out = [0u8; 128];
    let n = s.next_command(&mut out)?;
    let p = decode(&out[..n]).unwrap();
    let (flags, msg, _) = sub_header(p.body).unwrap();
    assert_eq!((p.channel, p.iface, flags), (CHANNEL_CMD, 0, COMM_FLAGS));
    Some((p.seq, msg.to_vec()))
}

fn answer(s: &mut Start, seq: u8, flags: u8, first: u8, retcode: u32) -> Option<u32> {
    let mut body = vec![flags, 0, 1, 0];
    body.extend(retcode.to_le_bytes());
    body.extend([first, 0, 0, 0]);
    s.reply(Packet { channel: CHANNEL_CMD, seq, iface: 0, body: &body })
}

#[test]
fn each_interface_is_enabled_once_announced_whole_in_the_order_they_come() {
    let mut s = Start::default();
    feed(&mut s, &init(3, "multi-touch", true, None));
    feed(&mut s, &[0xf1, 3]);
    assert_eq!(sent(&mut s), None, "its announcement is not whole");
    feed(&mut s, &init(2, "keyboard", false, None));
    feed(&mut s, &init(1, "stm", false, None));
    feed(&mut s, &init(3, "multi-touch", false, None));
    for (seq, i) in [(0, 2), (1, 1), (2, 3)] {
        assert_eq!(sent(&mut s), Some((seq, vec![CMD_ENABLE_INTERFACE, i])));
        assert_eq!(sent(&mut s), None, "one command at a time");
        assert_eq!(answer(&mut s, seq, COMM_FLAGS, CMD_ENABLE_INTERFACE, 0), Some(0));
        assert_eq!(s.ifaces[usize::from(i)].unwrap().phase, Phase::Enabled);
    }
    feed(&mut s, &[0xf1, 1, 0, 0]);
    feed(&mut s, &[0xf1, 2]);
    let phase = |i: usize| s.ifaces[i].unwrap().phase;
    assert_eq!([phase(1), phase(2), phase(3)], [Phase::Ready, Phase::Ready, Phase::Enabled]);
}

#[test]
fn a_command_closes_only_on_its_own_reply_or_a_timeout() {
    let mut s = Start::default();
    feed(&mut s, &init(1, "stm", false, None));
    sent(&mut s).unwrap();
    assert_eq!(answer(&mut s, 1, COMM_FLAGS, CMD_ENABLE_INTERFACE, 0), None, "another sequence");
    assert_eq!(answer(&mut s, 0, 0x40, CMD_ENABLE_INTERFACE, 0), None, "other flags");
    assert_eq!(answer(&mut s, 0, COMM_FLAGS, 0x77, 0), None, "another report");
    assert_eq!(answer(&mut s, 0, COMM_FLAGS, CMD_ENABLE_INTERFACE, 5), Some(5));
    assert_eq!(s.ifaces[1].unwrap().phase, Phase::Failed);
    feed(&mut s, &init(4, "x", false, None));
    feed(&mut s, &[0xf1, 1]);
    assert_eq!(sent(&mut s).map(|c| c.0), Some(1), "the sequence moved on");
    s.timed_out();
    assert_eq!(s.ifaces[4].unwrap().phase, Phase::Failed);
    assert_eq!(answer(&mut s, 1, COMM_FLAGS, CMD_ENABLE_INTERFACE, 0), None, "too late");
}

#[test]
fn a_gpio_command_for_the_asked_gpio_is_pulsed_and_any_other_refused() {
    let mut s = Start::default();
    s.gpio_pulse = true;
    feed(&mut s, &init(3, "multi-touch", false, Some(7)));
    assert_eq!(sent(&mut s), Some((0, vec![CMD_ENABLE_INTERFACE, 3])));
    s.timed_out();
    let ev = [0xa0, 3, 7, 0, GPIO_PULSE];
    assert_eq!(feed(&mut s, &ev), Some(Action::PulseGpio { iface: 3, gpio: 7 }));
    let (_, ack) = sent(&mut s).unwrap();
    assert_eq!(ack[..5], [CMD_ACK_GPIO_CMD, 0, 0, 0, 0]);
    assert_eq!(ack[5..], ev);
    answer(&mut s, 1, COMM_FLAGS, CMD_ACK_GPIO_CMD, 0).unwrap();
    for bad in [[0xa0, 3, 8, 0, GPIO_PULSE], [0xa0, 3, 7, 0, 1], [0xa0, 5, 7, 0, GPIO_PULSE]] {
        assert_eq!(feed(&mut s, &bad), None);
        let (_, ack) = sent(&mut s).unwrap();
        assert_eq!(ack[1..5], GPIO_REFUSED.to_le_bytes());
        s.timed_out();
    }
    let mut long = [0u8; 30];
    long[..5].copy_from_slice(&[0xa0, 3, 7, 0, GPIO_PULSE]);
    assert_eq!(s.event(event(&long).unwrap(), &long), Err(StartError::TooLong));
}

#[test]
fn without_a_gpio_to_pulse_every_gpio_command_is_refused() {
    let mut s = Start::default();
    feed(&mut s, &init(3, "multi-touch", false, Some(7)));
    assert_eq!(sent(&mut s), Some((0, vec![CMD_ENABLE_INTERFACE, 3])));
    s.timed_out();
    assert_eq!(feed(&mut s, &[0xa0, 3, 7, 0, GPIO_PULSE]), None);
    let (_, ack) = sent(&mut s).unwrap();
    assert_eq!(ack[1..5], GPIO_REFUSED.to_le_bytes(), "never acknowledged as done");
}
