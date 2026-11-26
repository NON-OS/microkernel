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

//! A DATA cell past either delivery window closes the circuit instead of
//! landing in a buffer: an exit cannot grow this side's memory past the
//! room its SENDMEs granted.

use crate::window_rule::within_windows;

#[test]
fn a_cell_is_taken_only_with_room_in_both_windows() {
    assert!(within_windows(1000, Some(500)), "a fresh circuit and stream");
    assert!(within_windows(1, Some(1)), "the last cell of each window");
    assert!(within_windows(1, None), "a cell for a stream this side no longer holds spends only the circuit");
    assert!(!within_windows(0, Some(500)), "the circuit window spent");
    assert!(!within_windows(500, Some(0)), "the stream window spent");
    assert!(!within_windows(-3, None), "past the circuit window");
    assert!(!within_windows(i32::MIN, Some(i32::MIN)));
}

/// The handler asks before it moves a count or keeps a byte, and ends the
/// circuit on a refusal.
#[test]
fn the_data_handler_asks_before_it_keeps_anything() {
    let src = include_str!("../../capsule_net_anon/src/manager/inbound/data.rs");
    let ask = src.find("within_windows(room, stream_room)").expect("the rule");
    let dead = src.find("CircuitStage::Dead").expect("the circuit ended");
    let first_spend = src.find("deliver_window.saturating_sub(1)").expect("a window spent");
    let keep = src.find("stream.inbound.extend_from_slice(body)").expect("the body kept");
    assert!(ask < dead && dead < first_spend && first_spend < keep);
}

/// Two windows of cells at most, then the circuit is closed: walking the
/// rule as the handler spends the windows.
#[test]
fn an_exit_ignoring_the_window_is_stopped_at_its_edge() {
    let (mut circuit, mut stream) = (1000i32, 500i32);
    let mut taken = 0;
    while within_windows(circuit, Some(stream)) {
        circuit -= 1;
        stream -= 1;
        taken += 1;
        assert!(taken <= 1000, "never past the circuit window");
    }
    assert_eq!(taken, 500, "with no SENDME sent, the stream window stops it first");
}
