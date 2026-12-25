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

//! Bluetooth turned off in Settings (`BluetoothRadio`): the live link is
//! ended with one Disconnect, the controller told to Reset as it is given
//! back, and nothing more is sent to it while the switch stays off. The
//! switch is read from the store at most once a second (`run/power.rs`).

use crate::air::Act;
use crate::fixture::{air, keyboard, link};
use crate::link::{forget, hang_up, End, OFF};
use crate::power::{Power, IDLE_MS, LOOK_MS};
use nonos_bt_hci::HciError;
use nonos_bt_wire::hci::opcode as op;

fn opcode(c: &[u8]) -> u16 {
    u16::from_le_bytes([c[0], c[1]])
}

/// The run as `run/links.rs` and `run/controller.rs` take it once the
/// switch reads off: the link that `link()` ended is hung up, then the
/// controller is reset; the commands sent from the switch on are counted.
#[test]
fn off_sends_one_disconnect_and_one_reset_then_nothing() {
    let (mut host, ours, mut env) = keyboard();
    air(&mut host).script.extend([Act::Drop(0x13)]);
    env.user.off = true;
    let (end, s) = link(&mut host, &ours, &mut env).unwrap();
    assert_eq!(end, End::GaveUp(OFF));
    let during = air(&mut host).commands.len();
    hang_up(&mut host, s.handle).unwrap();
    forget(&mut host, &HciError::Off);
    let sent: Vec<u16> = air(&mut host).commands[during..].iter().map(|c| opcode(c)).collect();
    assert_eq!(sent, [op::DISCONNECT.0, op::RESET.0], "one Disconnect, one Reset");

    // Off from here: each turn of the run asks the switch first, and a
    // switch that reads off sends nothing, for a minute of turns.
    let mut power = Power::new();
    let count = air(&mut host).commands.len();
    let mut t = 0;
    while t < 60_000 {
        if power.on(t, || Some(false)) {
            let _ = host.command(op::RESET, &[]);
        }
        t += 250;
    }
    assert_eq!(air(&mut host).commands.len(), count, "nothing sent while off");
}

#[test]
fn a_switch_not_read_yet_keeps_the_radio_down() {
    let mut power = Power::new();
    assert!(!power.on(0, || None), "the store not answering: down");
    assert!(!power.known(), "and not said to be off");
    assert!(!power.on(LOOK_MS, || None));
    assert!(power.on(2 * LOOK_MS, || Some(true)), "up once it reads on");
    assert!(power.known());
}

#[test]
fn the_store_is_asked_at_most_once_a_second() {
    let mut power = Power::new();
    let mut asked = 0;
    for t in (0..10_000).step_by(10) {
        power.on(t, || {
            asked += 1;
            Some(true)
        });
    }
    assert_eq!(asked, 10, "once a second over ten seconds");
}

#[test]
fn off_takes_hold_within_a_second() {
    let mut power = Power::new();
    assert!(power.on(0, || Some(true)));
    let mut off_at = None;
    for t in 1..=2 * LOOK_MS {
        if !power.on(t, || Some(false)) {
            off_at = Some(t);
            break;
        }
    }
    assert_eq!(off_at, Some(LOOK_MS), "the radio runs on at most LOOK_MS");
}

#[test]
fn a_store_that_stops_answering_keeps_the_last_reading() {
    let mut power = Power::new();
    assert!(!power.on(0, || Some(false)));
    assert!(!power.on(LOOK_MS, || None), "still off, not up on a lost answer");
    assert!(power.on(2 * LOOK_MS, || Some(true)));
    assert!(power.on(3 * LOOK_MS, || None), "still on");
}

/// A controller up with nothing to look for, waking each `idle_ms` to read
/// the setting, turned off at `off_ms`: its wakeups in a minute, and how
/// long after the turning off the radio still ran.
fn idle(idle_ms: u64, off_ms: u64) -> (u64, u64) {
    let (mut power, mut now, mut wakes) = (Power::new(), 0u64, 0u64);
    loop {
        if !power.on(now, || Some(now < off_ms)) {
            return (wakes * 60_000 / now.max(1), now - off_ms);
        }
        now += idle_ms;
        wakes += 1;
    }
}

#[test]
fn an_idle_controller_wakes_once_a_second_and_still_stops_within_one() {
    let (was, _) = idle(250, 60_000);
    let (now, _) = idle(IDLE_MS, 60_000);
    assert_eq!((was, now), (240, 60), "wakeups a minute, before and after");
    for off in [1, 499, 999, 1_000, 1_001, 30_250, 59_999] {
        let (_, ran) = idle(IDLE_MS, off);
        assert!(ran <= LOOK_MS, "off at {off} ms: ran {ran} ms on");
    }
}
