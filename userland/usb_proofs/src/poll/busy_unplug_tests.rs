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

//! A keyboard pulled out with a key held, beside a mouse that keeps moving.
//! The mouse's reports put the rescan off, and only a rescan reads the
//! keyboard's port empty and lets its key up: the key repeated into the
//! focused window for as long as the mouse moved. Here the loop's parts run
//! as the loop runs them, a pass each millisecond, and the key comes up
//! within BUSY_RESCAN_MS of the pull; within FAILED_RESCAN_MS when the
//! controller driver answers the gone keyboard's reads with an error.

use super::drain_endpoint::{drain_endpoint, Drained};
use super::rescan::{Rescan, BUSY_RESCAN_MS, FAILED_RESCAN_MS};
use crate::descriptors::HidKind;
use crate::endpoints::{ep, posted};
use crate::enumerate::drop_port::drop_port;
use crate::enumerate::Leaving;
use crate::state::State;
use crate::xhci::interrupt::{clear, fail, queue};
use nonos_libc::{reset, INPUT_KIND_KEY_DOWN as KEY_DOWN, INPUT_KIND_KEY_UP as KEY_UP};

const KBD: (u8, u8, u8) = (1, 1, 3);
const MOUSE: (u8, u8, u8) = (2, 2, 5);
const A_DOWN: [u8; 8] = [0, 0, 0x04, 0, 0, 0, 0, 0];
/// The key is held a second, long enough to repeat, before the pull.
const PULLED_AT: u64 = 1_000;

/// When the key came up, and how many presses and repeats were posted
/// after the pull. `reads_fail`: the gone keyboard's reads answer an error.
fn pull_beside_a_moving_mouse(reads_fail: bool) -> (u64, usize) {
    reset();
    clear();
    let (mut state, mut buf) = (State::new(), [0u8; 64]);
    let mut eps = vec![
        ep(KBD.0, KBD.1, KBD.2, HidKind::Keyboard),
        ep(MOUSE.0, MOUSE.1, MOUSE.2, HidKind::Mouse),
    ];
    let mut ports = Rescan::new(0);
    queue(KBD.2, &A_DOWN);
    let mut after_pull = 0;
    for t in 0..3_000u64 {
        if t == PULLED_AT && reads_fail {
            fail(KBD.2);
        }
        queue(MOUSE.2, &[0, 1, 1]);
        let mut d = Drained::default();
        for e in eps.iter_mut() {
            d = d.with(drain_endpoint(&mut state, e, &mut buf, t));
        }
        if d.heard {
            ports.heard(t);
        }
        if d.failed {
            ports.failed();
        }
        eps.iter_mut().for_each(|e| e.dev.tick(t));
        let keys: Vec<u16> = posted()
            .into_iter()
            .map(|(k, _)| k)
            .filter(|&k| k == KEY_DOWN || k == KEY_UP)
            .collect();
        if t >= PULLED_AT {
            after_pull += keys.iter().filter(|&&k| k == KEY_DOWN).count();
        }
        if t >= PULLED_AT && ports.rescan(t) {
            assert_eq!(drop_port(&mut eps, KBD.0, &mut Leaving::new()), vec![KBD.1]);
            assert_eq!(posted(), vec![(KEY_UP, u32::from(b'a'))], "the held key comes up");
            return (t, after_pull);
        }
        if t < PULLED_AT {
            let _ = ports.rescan(t);
        }
    }
    panic!("the keyboard's port was never looked at while the mouse moved");
}

#[test]
fn a_keyboard_pulled_beside_a_moving_mouse_lets_its_key_up_within_100_ms() {
    let (up_at, repeats) = pull_beside_a_moving_mouse(false);
    assert!(up_at <= PULLED_AT + BUSY_RESCAN_MS, "up at {up_at}");
    assert!(repeats <= 4, "{repeats} repeats after the pull");
}

#[test]
fn a_pulled_keyboard_whose_reads_fail_lets_its_key_up_within_8_ms() {
    let (up_at, repeats) = pull_beside_a_moving_mouse(true);
    assert!(up_at <= PULLED_AT + FAILED_RESCAN_MS, "up at {up_at}");
    assert!(repeats <= 1, "{repeats} repeats after the pull");
}
