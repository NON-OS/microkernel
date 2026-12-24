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

//! The trackpad brought up against a model of MTP at its command channel:
//! the firmware, two resets, the wait, the request for its surface, in that
//! order and each once; every refusal, silence and missing part ends it
//! with its own word, within a bound, and never touches the keyboard.

use super::dchid_send_tests::{answer, feed, init, sent};
use crate::apple::dchid_pad::*;
use crate::apple::dchid_start::*;

const PAD: u8 = 3;
const AT: u64 = 0x12_3456_8000;
const LEN: u32 = 0xabcde;

type Word = Told<&'static str>;

/// STM and the keyboard up, the trackpad announced and, if `on`, enabled.
fn started(gpio: Option<u16>, on: bool) -> Start {
    let mut s = Start::default();
    feed(&mut s, &init(1, "stm", None));
    done(&mut s, 0);
    feed(&mut s, &[0xf1, 1]);
    feed(&mut s, &init(2, "keyboard", None));
    feed(&mut s, &init(PAD, "multi-touch", gpio));
    done(&mut s, 0);
    if on {
        done(&mut s, 0);
    }
    s
}

/// MTP answers the next command with `retcode`; the command.
fn done(s: &mut Start, retcode: u32) -> Vec<u8> {
    let (iface, seq, flags, msg) = sent(s).expect("a command");
    assert_eq!((iface, flags), (0, COMM_FLAGS));
    assert_eq!(answer(s, iface, seq, flags, &msg[..1], retcode), Some(retcode));
    msg
}

fn step(p: &mut Pad, s: &mut Start, now: u64) -> Word {
    p.step(s, now, |i| {
        assert_eq!(i, PAD);
        Ok((AT, LEN))
    })
}

/// No firmware is asked for any more.
fn no_load(p: &mut Pad, s: &mut Start, now: u64) -> Word {
    p.step(s, now, |_| panic!("the firmware asked for"))
}

/// Up to the wait for ready, which begins at `now`.
fn loaded(now: u64) -> (Pad, Start) {
    let (mut p, mut s) = (Pad::default(), started(None, true));
    assert_eq!(step(&mut p, &mut s, 0), Told::Nothing);
    let mut want = vec![CMD_SEND_FIRMWARE, 2, 0, PAD];
    want.extend(AT.to_le_bytes());
    want.extend(LEN.to_le_bytes());
    assert_eq!(done(&mut s, 0), want);
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Nothing);
    assert_eq!(done(&mut s, 9), [CMD_RESET_INTERFACE, 1, PAD, 0], "its answer is not held to");
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Nothing);
    assert_eq!(done(&mut s, 9), [CMD_RESET_INTERFACE, 1, PAD, 2]);
    assert_eq!(no_load(&mut p, &mut s, now), Told::Nothing);
    assert_eq!(sent(&mut s), None, "nothing is asked before it is ready");
    (p, s)
}

#[test]
fn firmware_two_resets_ready_then_its_surface() {
    let (mut p, mut s) = loaded(5);
    feed(&mut s, &[0xf1, PAD]);
    assert_eq!(no_load(&mut p, &mut s, 5 + READY_NS), Told::Nothing, "ready at the deadline");
    assert_eq!(sent(&mut s), Some((PAD, 0, FEATURE_GET, vec![SURFACE_REPORT])));
    assert_eq!(no_load(&mut p, &mut s, 6), Told::Nothing);
    let data: Vec<u8> = (0..17).map(|i| SURFACE_REPORT.wrapping_add(i)).collect();
    answer(&mut s, PAD, 0, FEATURE_GET, &data, 0).unwrap();
    match no_load(&mut p, &mut s, 6) {
        Told::Surface { iface: PAD, answer } => assert_eq!(answer.bytes(), data),
        other => panic!("{other:?}"),
    }
    for now in [7, u64::MAX] {
        assert_eq!(no_load(&mut p, &mut s, now), Told::Nothing, "said once");
    }
    assert!(s.idle());
}

#[test]
fn a_pad_ready_already_is_sent_no_firmware() {
    let (mut p, mut s) = (Pad::default(), started(Some(7), true));
    feed(&mut s, &[0xf1, PAD]);
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Nothing);
    assert_eq!(sent(&mut s).map(|c| (c.0, c.3)), Some((PAD, vec![SURFACE_REPORT])));
}

#[test]
fn nothing_is_loaded_while_the_transport_has_a_command_to_send_or_out() {
    let (mut p, mut s) = (Pad::default(), started(None, true));
    feed(&mut s, &init(4, "actuator", None));
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Nothing, "one queued");
    let c = sent(&mut s).unwrap();
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Nothing, "one out");
    answer(&mut s, 0, c.1, COMM_FLAGS, &c.3[..1], 0).unwrap();
    step(&mut p, &mut s, 0);
    assert_eq!(done(&mut s, 0)[0], CMD_SEND_FIRMWARE);
}

#[test]
fn a_machine_without_the_interface_waits_and_sends_nothing() {
    let (mut p, mut s) = (Pad::default(), Start::default());
    feed(&mut s, &init(1, "stm", None));
    done(&mut s, 0);
    feed(&mut s, &[0xf1, 1]);
    feed(&mut s, &init(2, "multi-touc", None));
    done(&mut s, 0);
    assert_eq!(no_load(&mut p, &mut s, u64::MAX), Told::Nothing);
    assert!(s.idle());
}

#[test]
fn a_pad_that_needs_a_reset_line_is_left_alone_until_there_is_one() {
    let (mut p, mut s) = (Pad::default(), started(Some(7), true));
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Off(PadOff::ResetLine));
    assert!(s.idle(), "nothing sent");
    let (mut p, mut s) = (Pad::default(), started(Some(7), true));
    s.gpio_pulse = true;
    assert_eq!(step(&mut p, &mut s, 0), Told::Nothing);
    assert_eq!(done(&mut s, 0)[0], CMD_SEND_FIRMWARE);
}

#[test]
fn an_interface_not_enabled_or_without_firmware_is_off_once() {
    let (mut p, mut s) = (Pad::default(), started(None, false));
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Nothing, "its enable is out");
    done(&mut s, 5);
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Off(PadOff::NotEnabled));
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Nothing);
    let (mut p, mut s) = (Pad::default(), started(None, true));
    assert_eq!(p.step(&mut s, 0, |_| Err("none")), Told::Off(PadOff::Firmware("none")));
    assert_eq!(no_load(&mut p, &mut s, 0), Told::Nothing);
    assert!(s.idle(), "nothing sent");
}

#[test]
fn firmware_refused_or_never_answered_is_off() {
    for refused in [true, false] {
        let (mut p, mut s) = (Pad::default(), started(None, true));
        step(&mut p, &mut s, 0);
        if refused {
            done(&mut s, 5);
        } else {
            sent(&mut s).unwrap();
            s.timed_out();
        }
        assert_eq!(no_load(&mut p, &mut s, 0), Told::Off(PadOff::NotLoaded));
        assert!(s.idle());
    }
}

#[test]
fn a_pad_never_ready_is_off_at_its_deadline() {
    let (mut p, mut s) = loaded(5);
    assert_eq!(no_load(&mut p, &mut s, 5 + READY_NS - 1), Told::Nothing);
    assert_eq!(no_load(&mut p, &mut s, 5 + READY_NS), Told::Off(PadOff::NotReady));
    feed(&mut s, &[0xf1, PAD]);
    assert_eq!(no_load(&mut p, &mut s, 5 + READY_NS), Told::Nothing, "too late");
    assert!(s.idle());
}

#[test]
fn a_surface_refused_or_never_given_is_off() {
    for refused in [true, false] {
        let (mut p, mut s) = loaded(0);
        feed(&mut s, &[0xf1, PAD]);
        no_load(&mut p, &mut s, 1);
        let seq = sent(&mut s).unwrap().1;
        if refused {
            answer(&mut s, PAD, seq, FEATURE_GET, &[SURFACE_REPORT], 5).unwrap();
        } else {
            s.timed_out();
        }
        assert_eq!(no_load(&mut p, &mut s, 1), Told::Off(PadOff::NoSurface));
    }
}

#[test]
fn the_keyboard_is_as_it_was_whatever_becomes_of_the_pad() {
    let (mut p, mut s) = loaded(0);
    assert_eq!(no_load(&mut p, &mut s, READY_NS), Told::Off(PadOff::NotReady));
    assert_eq!(s.ifaces[2].unwrap().phase, Phase::Enabled);
    feed(&mut s, &init(5, "tp_accel", None));
    assert_eq!(done(&mut s, 0), [CMD_ENABLE_INTERFACE, 5], "the transport goes on");
}
