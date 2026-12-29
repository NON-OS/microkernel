// NONOS Operating System (AGPL-3.0-or-later)
//! The time of day read over a controller made here: the time it gives, and
//! no time whenever the controller, the chip or the clock is not as expected.

use crate::spmi_read::*;
use crate::wall_clock::{read as clock, unix_ms, Clock};

const CLOCK: Clock = Clock { window: (0, 0x4000), device: 0xe, counter: 0x2002, offset: 0x2100 };
/// 29 December 2026, 12:00:00 and a half, UTC.
const NOW: u64 = 1_798_545_600_500;
const TICKS: u64 = 0x1234_5678;

/// A controller with the chip behind it.
struct Made {
    status: u32,
    event: u32,
    replies: Vec<u32>,
    sent: Vec<u32>,
    pauses: u32,
    /// Ticks the counter moves at each read of it.
    step: i64,
    ticks: i64,
    offset: i64,
    silent: bool,
    flip: u32,
}

fn made() -> Made {
    let offset = (NOW as i64 * 32768 / 1000) - TICKS as i64;
    let (status, ticks) = (COMMANDS_EMPTY, TICKS as i64);
    let (event, replies, sent, pauses) = (0, vec![], vec![], 0);
    Made { status, event, replies, sent, pauses, step: 1, ticks, offset, silent: false, flip: 0 }
}

impl Bus for Made {
    fn read(&mut self, at: u64) -> u32 {
        match at {
            STATUS => self.status | if self.replies.is_empty() { REPLIES_EMPTY } else { 0 },
            EVENT => self.event,
            REPLY => self.replies.remove(0),
            _ => panic!("read of {at:#x}"),
        }
    }
    fn write(&mut self, at: u64, value: u32) {
        if at == EVENT {
            self.event &= !value;
            return;
        }
        assert_eq!(at, COMMAND);
        self.sent.push(value);
        if self.silent {
            return;
        }
        let v = match value >> 16 {
            0x2002 => {
                self.ticks += self.step;
                ((self.ticks - self.step) as u64) << 1 | 1
            }
            _ => self.offset as u64 & 0xffff_ffff_ffff,
        };
        self.replies = vec![(0x3f << 16 | value & 0xfff) ^ self.flip, v as u32, (v >> 32) as u32];
        self.event |= REPLIED;
    }
    fn pause(&mut self) {
        self.pauses += 1;
    }
}

#[test]
fn the_time_of_day_is_read() {
    let mut m = made();
    assert!(clock(&mut m, &CLOCK).unwrap().abs_diff(NOW) <= 1);
    assert_eq!(m.sent, [0x2002_8e3d, 0x2100_8e3d, 0x2002_8e3d], "reads and nothing else");
    assert!(m.replies.is_empty() && m.event == 0, "nothing is left behind");
}

#[test]
fn a_controller_in_use_is_sent_nothing() {
    let mut busy = Made { status: 0, ..made() };
    assert_eq!((clock(&mut busy, &CLOCK), busy.sent.len()), (None, 0));
    let mut late = Made { replies: vec![1], ..made() };
    assert_eq!((clock(&mut late, &CLOCK), late.sent.len()), (None, 0));
}

#[test]
fn a_controller_that_stays_silent_is_waited_for_and_given_up() {
    let mut m = Made { silent: true, ..made() };
    assert_eq!((clock(&mut m, &CLOCK), m.pauses, m.sent.len()), (None, TRIES, 1));
    let mut lost = Made { silent: true, event: REPLIED, ..made() };
    assert_eq!((clock(&mut lost, &CLOCK), lost.pauses), (None, TRIES));
}

#[test]
fn a_reply_to_another_command_or_with_a_byte_missing_is_no_time() {
    for bit in [0, 3, 8, 11, 16, 21, 22, 31] {
        let mut m = Made { flip: 1 << bit, ..made() };
        assert_eq!(clock(&mut m, &CLOCK), None, "header bit {bit}");
    }
}

#[test]
fn a_counter_that_goes_back_or_jumps_is_no_time() {
    for (step, good) in [(0, true), (32_000, true), (-64, false), (32_768 + 64, false)] {
        assert_eq!(clock(&mut Made { step, ..made() }, &CLOCK).is_some(), good, "{step}");
    }
}

#[test]
fn a_time_before_2026_or_from_2100_is_no_time() {
    let at = |s: i64| unix_ms([0; 6], ((s << 15) as u64).to_le_bytes()[..6].try_into().unwrap());
    assert_eq!(at(1_767_225_600), Some(1_767_225_600_000));
    assert_eq!(at(4_102_444_799), Some(4_102_444_799_000));
    assert_eq!([at(1_767_225_599), at(4_102_444_800), at(0)], [None; 3]);
    assert_eq!(unix_ms([0xff; 6], [0xff; 6]), None);
    assert_eq!(unix_ms([0; 6], [0, 0, 0, 0, 0, 0x80]), None, "a negative offset alone");
}

#[test]
fn an_offset_below_zero_is_taken_off_the_counter() {
    let ahead = Made { ticks: NOW as i64 * 32768 / 1000 + 5000, offset: -5000, ..made() };
    assert!(clock(&mut { ahead }, &CLOCK).unwrap().abs_diff(NOW) <= 1);
}

#[test]
fn a_command_names_one_of_sixteen_chips_and_changes_nothing_else() {
    assert_eq!(command(0xfe, 0x2002), command(0xe, 0x2002));
    assert_eq!(command(0xff, 0) & 0xf0f8, 0x8038, "a read, the last of its batch");
}
