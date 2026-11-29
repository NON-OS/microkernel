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

use super::route::{step, when_full, Full, Route, Routes, StdinRoute, Step, MAX_HOPS, ROUTE_BITS, STDIN_BITS};

#[test]
fn zero_is_what_every_start_had_before() {
    // A request with nothing set, as every caller sent until now, keeps the
    // capsule's own inbox and its drop-when-full.
    assert_eq!(Routes::from_request(0), Some(Routes::DEFAULT));
    assert_eq!(Routes::DEFAULT, Routes { stdout: Route::Own, stdin: StdinRoute::Own });
    assert_eq!(step(Route::Own), Step::Inbox(Route::Own));
    assert_eq!(when_full(Route::Own, true), Full::Drop);
    assert_eq!(when_full(Route::Own, false), Full::Drop);
}

#[test]
fn each_pair_of_routes_reads_back_from_its_bits() {
    for stdout in [Route::Own, Route::Pipe, Route::Parent, Route::Null] {
        assert_eq!(Route::from_bits(stdout.bits()), stdout);
        for stdin in [StdinRoute::Own, StdinRoute::Parent] {
            let r = Routes { stdout, stdin };
            assert_eq!(Routes::from_bits(r.bits()), r);
            assert_eq!(Routes::from_request(r.bits() as u32), Some(r));
        }
    }
}

#[test]
fn every_bit_outside_the_two_fields_is_refused() {
    for bit in (0..32).map(|b| 1u32 << b).filter(|b| b & (ROUTE_BITS | STDIN_BITS) == 0) {
        assert_eq!(Routes::from_request(bit), None, "bit {bit:#x}");
        assert_eq!(Routes::from_request(bit | 1 | (1 << 4)), None, "bit {bit:#x} with both routes");
    }
    assert_eq!(Routes::from_request(u32::MAX), None);
}

#[test]
fn stderr_bits_stay_kept() {
    // Bits 2-3 are kept for stderr's route: refused until it is given one.
    assert_eq!(Routes::from_request(1 << 2), None);
    assert_eq!(Routes::from_request(1 << 3), None);
}

#[test]
fn stdin_values_not_yet_given_a_meaning_are_refused() {
    assert_eq!(Routes::from_request(1 << 4).map(|r| r.stdin), Some(StdinRoute::Parent));
    assert_eq!(Routes::from_request(2 << 4), None);
    assert_eq!(Routes::from_request(3 << 4), None);
}

#[test]
fn the_two_routes_are_independent() {
    let r = Routes::from_request(3 | (1 << 4)).expect("null stdout, inherited stdin");
    assert_eq!(r, Routes { stdout: Route::Null, stdin: StdinRoute::Parent });
    let r = Routes::from_request(1).expect("piped stdout, own stdin");
    assert_eq!(r, Routes { stdout: Route::Pipe, stdin: StdinRoute::Own });
}

#[test]
fn a_pipe_waits_for_a_living_reader_and_breaks_without_one() {
    assert_eq!(when_full(Route::Pipe, true), Full::Wait);
    assert_eq!(when_full(Route::Pipe, false), Full::Broken);
}

#[test]
fn only_a_pipe_ever_waits() {
    for r in [Route::Own, Route::Parent, Route::Null] {
        assert_eq!(when_full(r, true), Full::Drop, "{r:?}");
    }
}

#[test]
fn inherited_goes_up_and_null_goes_nowhere() {
    assert_eq!(step(Route::Pipe), Step::Inbox(Route::Pipe));
    assert_eq!(step(Route::Parent), Step::ToParent);
    assert_eq!(step(Route::Null), Step::Discard);
}

#[test]
fn a_chain_of_inherited_streams_ends_within_the_hop_bound() {
    // A write from the deepest child a bounded tree allows climbs through
    // every ancestor and stops at the top one: MAX_DEPTH + 1 steps.
    let depth = crate::spawn_bounds::child_bounds::MAX_DEPTH;
    assert!(depth + 1 <= MAX_HOPS, "depth {depth} against {MAX_HOPS} hops");
}
