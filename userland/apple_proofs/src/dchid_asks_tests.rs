// NONOS Operating System (AGPL-3.0-or-later)
//! What MTP asks of the host, through the pump, with STM and a keyboard up: a
//! line is refused in the form and for the actions macOS answers, a call
//! always; what is out of form, unknown or too much is dropped; and none of it
//! ends the transport or keeps an interface announced later from its enable.

use crate::apple::dchid_asks::ANSWERS;
use crate::apple::dchid_start::{Phase, GPIO_REFUSED};
use crate::mtp_model::{init, Mtp};

pub const PAD: u8 = 1;
const LINE: u16 = 0x0107;

pub fn up() -> Mtp {
    let mut m = Mtp::with_a_keyboard();
    m.event(&init(PAD, "multi-touch", Some(LINE)));
    m.answer_all();
    m.take_sent();
    m
}

/// The full form: 20 bytes, and `data` with its length when there is any.
fn line(iface: u8, gpio: u16, action: u32, data: Option<&[u8]>) -> Vec<u8> {
    let mut d = vec![0xa0, iface];
    d.extend(gpio.to_le_bytes());
    d.extend(action.to_le_bytes());
    d.extend([0x5a; 12]);
    if let Some(x) = data {
        d.extend((x.len() as u32).to_le_bytes());
        d.extend(x);
    }
    d
}

pub fn call(iface: u8, len: u32, data: &[u8]) -> Vec<u8> {
    let mut d = vec![0xb5, 0, iface, 0];
    d.extend(b"fn-name\0");
    d.extend(1..=12);
    d.extend(len.to_le_bytes());
    d.extend(data);
    d
}

#[test]
fn a_line_is_refused_for_the_actions_macos_answers_and_no_other() {
    let mut m = up();
    for action in (0..12).chain([0x103, 0x0300_0000]) {
        let data = (6..=9).contains(&action).then_some(&[1u8, 2, 3][..]);
        let ask = line(PAD, LINE, action, data);
        m.event(&ask);
        m.answer_all();
        let refusal = [&[0xa1][..], &GPIO_REFUSED.to_le_bytes(), &ask[..20]].concat();
        let answered = [3, 4, 5, 7, 9].contains(&action);
        assert_eq!(m.take_sent(), if answered { vec![refusal] } else { vec![] }, "{action}");
    }
    for unknown in [line(PAD, 7, 3, None), line(9, LINE, 3, None)] {
        m.event(&unknown);
        assert_eq!(m.take_sent().len(), 0);
    }
    assert!(m.said.iter().all(|n| !n.dropped), "heard, and not answered");
}

#[test]
fn a_line_of_any_other_length_is_dropped() {
    let mut m = up();
    let data = line(PAD, LINE, 7, Some(&[1, 2, 3]));
    for bad in [
        &line(PAD, LINE, 3, None)[..19],
        &line(PAD, LINE, 3, Some(&[]))[..],
        &data[..data.len() - 1],
        &line(PAD, LINE, 7, None)[..],
        &[&data[..], &[0]].concat()[..],
    ] {
        m.said.clear();
        m.event(bad);
        m.event(bad);
        assert_eq!(m.take_sent().len(), 0, "{} bytes", bad.len());
        assert!(m.said.iter().all(|n| n.dropped));
    }
    assert!(m.keyboard_types());
}

#[test]
fn a_pulse_is_the_whole_action_on_the_whole_resource() {
    let mut m = up();
    m.start.gpio_pulse = true;
    m.event(&line(PAD, LINE, 3, None));
    m.answer_all();
    assert_eq!(m.take_sent()[0][1..5], [0; 4]);
    m.event(&line(PAD, LINE & 0xff, 3, None));
    m.event(&line(PAD, LINE, 0x103, None));
    assert_eq!((m.take_sent().len(), m.pulses), (0, vec![(PAD, LINE)]));
}

#[test]
fn a_call_is_answered_as_failed_and_only_in_its_exact_length() {
    let mut m = up();
    let ask = call(PAD, 2, &[8, 9]);
    m.event(&ask);
    let mut want = vec![0xb6, 1, PAD, 0];
    want.extend(&ask[4..24]);
    want.extend(GPIO_REFUSED.to_le_bytes());
    want.resize(40, 0);
    assert_eq!(m.take_sent(), [want]);
    m.answer_all();
    let note = m.said.last().unwrap();
    assert_eq!((note.iface, note.name), (Some(PAD), Some(*b"fn-name\0")));
    for bad in [call(PAD, 3, &[8, 9]), call(PAD, 1, &[8, 9]), call(16, 0, &[]), ask[..27].into()] {
        m.event(&bad);
        assert_eq!(m.take_sent().len(), 0);
    }
    m.event(&call(PAD, u32::MAX, &[8, 9]));
    assert!(m.keyboard_types());
}

#[test]
fn a_flood_waits_in_four_places_and_the_next_interface_is_enabled() {
    let mut m = up();
    for _ in 0..200 {
        m.event(&line(PAD, LINE, 3, None));
        m.event(&call(PAD, 0, &[]));
    }
    for i in 4..16 {
        m.event(&init(i, "vendor", None));
    }
    m.answer_all();
    let sent = m.take_sent();
    assert_eq!(sent.iter().filter(|c| c[0] != 0xb4).count(), ANSWERS + 1, "one was out");
    assert_eq!(sent.iter().filter(|c| c[0] == 0xb4).count(), 12);
    assert!(m.start.ifaces[4..].iter().all(|f| f.unwrap().phase == Phase::Enabled));
    assert!(m.keyboard_types());
}

#[test]
fn a_flood_never_answered_keeps_an_enable_back_by_five_commands() {
    let mut m = up();
    (0..200).for_each(|_| m.event(&call(PAD, 0, &[])));
    m.event(&init(4, "vendor", None));
    (0..=ANSWERS).for_each(|_| m.silence());
    assert_eq!(m.take_sent(), [[0xb4, 4]]);
    assert!(m.keyboard_types());
}
