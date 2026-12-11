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
//! A tunnelled stream queues and readiness (tunnel/rules.rs): a send is
//! taken whole or held until it fits, a read of an empty queue says nothing yet,
//! the end, or gone by the phase of the tunnel, and the loop comes back to its
//! tunnels only as often as they need.

use crate::tunnel_rules::{
    empty_read, free_stream, level, send_fits, wait_for, EmptyRead, Phase, BUSY_WAIT_MS, FINISHED,
    IDLE_ASK_MS, OUT_MAX, READABLE, WRITABLE,
};

#[test]
fn a_send_is_taken_only_whole_and_only_while_open() {
    assert!(send_fits(Phase::Open, 0, OUT_MAX));
    assert!(!send_fits(Phase::Open, 1, OUT_MAX));
    assert!(send_fits(Phase::Open, 0, OUT_MAX + 1), "an empty queue takes any send");
    assert!(send_fits(Phase::Open, OUT_MAX - 10, 10));
    for phase in [Phase::Opening, Phase::Ended, Phase::Broken] {
        assert!(!send_fits(phase, 0, 1), "{phase:?}");
    }
    assert!(!send_fits(Phase::Open, usize::MAX, 2), "no overflow");
}

#[test]
fn readiness_follows_what_is_held() {
    assert_eq!(level(Phase::Opening, 0, 0), 0, "nothing until it opens");
    assert_eq!(level(Phase::Open, 0, 0), WRITABLE);
    assert_eq!(level(Phase::Open, 5, 0), READABLE | WRITABLE);
    assert_eq!(level(Phase::Open, 0, OUT_MAX), 0, "no room, nothing to read");
    assert_eq!(level(Phase::Ended, 5, 0), READABLE, "the last bytes first");
    assert_eq!(level(Phase::Ended, 0, 0), READABLE | FINISHED);
    assert_eq!(level(Phase::Broken, 0, 0), READABLE | FINISHED);
}

#[test]
fn an_empty_read_says_what_the_phase_is() {
    assert_eq!(empty_read(Phase::Opening), EmptyRead::Nothing);
    assert_eq!(empty_read(Phase::Open), EmptyRead::Nothing);
    assert_eq!(empty_read(Phase::Ended), EmptyRead::End);
    assert_eq!(empty_read(Phase::Broken), EmptyRead::Gone);
}

#[test]
fn streams_are_named_one_to_twenty_three() {
    assert_eq!(free_stream([].into_iter()), Some(1));
    assert_eq!(free_stream([1, 2, 4].into_iter()), Some(3));
    assert_eq!(free_stream(1..24), None, "every stream taken");
    assert_eq!(free_stream([0].into_iter()), Some(1), "stream 0 is never named");
}

#[test]
fn the_loop_comes_back_as_often_as_tunnels_need() {
    assert_eq!(wait_for(true, false), Some(BUSY_WAIT_MS));
    assert_eq!(wait_for(true, true), Some(BUSY_WAIT_MS));
    assert_eq!(wait_for(false, true), Some(IDLE_ASK_MS as u64));
    assert_eq!(wait_for(false, false), None);
}
