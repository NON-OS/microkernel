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

use super::route::{
    err_step, has_reader, kept_after_end, may_drain, step, when_full, ErrRoute, ErrStep, Full,
    NotTheParent, Route, Routes, StdinRoute, Step, MAX_HOPS, ROUTE_BITS, STDERR_BITS, STDIN_BITS,
};

#[test]
fn zero_is_what_every_start_had_before() {
    // A request with nothing set, as every caller sent until now, keeps the
    // the inbox of capsule and its drop-when-full.
    assert_eq!(Routes::from_request(0), Some(Routes::DEFAULT));
    assert_eq!(
        Routes::DEFAULT,
        Routes { stdout: Route::Own, stderr: ErrRoute::Stdout, stdin: StdinRoute::Own }
    );
    // And stderr with it, one stream as before stderr had a route.
    assert_eq!(err_step(Routes::DEFAULT.stderr), ErrStep::AsStdout);
    assert_eq!(step(Route::Own), Step::Inbox(Route::Own));
    assert_eq!(when_full(Route::Own, true), Full::Drop);
    assert_eq!(when_full(Route::Own, false), Full::Drop);
}

#[test]
fn each_set_of_routes_reads_back_from_its_bits() {
    let errs = [ErrRoute::Stdout, ErrRoute::Pipe, ErrRoute::Parent, ErrRoute::Null];
    for stdout in [Route::Own, Route::Pipe, Route::Parent, Route::Null] {
        assert_eq!(Route::from_bits(stdout.bits()), stdout);
        for stderr in errs {
            assert_eq!(ErrRoute::from_bits(stderr.bits()), stderr);
            for stdin in [StdinRoute::Own, StdinRoute::Parent] {
                let r = Routes { stdout, stderr, stdin };
                assert_eq!(Routes::from_bits(r.bits()), r);
                assert_eq!(Routes::from_request(r.bits() as u32), Some(r));
            }
        }
    }
}

#[test]
fn every_bit_outside_the_three_fields_is_refused() {
    for bit in
        (0..32).map(|b| 1u32 << b).filter(|b| b & (ROUTE_BITS | STDERR_BITS | STDIN_BITS) == 0)
    {
        assert_eq!(Routes::from_request(bit), None, "bit {bit:#x}");
        assert_eq!(
            Routes::from_request(bit | 1 | (1 << 2) | (1 << 4)),
            None,
            "bit {bit:#x} with all three routes"
        );
    }
    assert_eq!(Routes::from_request(u32::MAX), None);
}

#[test]
fn stderr_takes_all_four_values_in_bits_2_and_3() {
    assert_eq!(Routes::from_request(0).map(|r| r.stderr), Some(ErrRoute::Stdout));
    assert_eq!(Routes::from_request(1 << 2).map(|r| r.stderr), Some(ErrRoute::Pipe));
    assert_eq!(Routes::from_request(2 << 2).map(|r| r.stderr), Some(ErrRoute::Parent));
    assert_eq!(Routes::from_request(3 << 2).map(|r| r.stderr), Some(ErrRoute::Null));
}

#[test]
fn stderr_steps_follow_its_route() {
    assert_eq!(err_step(ErrRoute::Stdout), ErrStep::AsStdout);
    assert_eq!(err_step(ErrRoute::Pipe), ErrStep::Inbox);
    assert_eq!(err_step(ErrRoute::Parent), ErrStep::ToParent);
    assert_eq!(err_step(ErrRoute::Null), ErrStep::Discard);
}

#[test]
fn stdin_values_not_yet_given_a_meaning_are_refused() {
    assert_eq!(Routes::from_request(1 << 4).map(|r| r.stdin), Some(StdinRoute::Parent));
    assert_eq!(Routes::from_request(2 << 4), None);
    assert_eq!(Routes::from_request(3 << 4), None);
}

#[test]
fn the_three_routes_are_independent() {
    let r = Routes::from_request(3 | (1 << 4)).expect("null stdout, inherited stdin");
    assert_eq!(
        r,
        Routes { stdout: Route::Null, stderr: ErrRoute::Stdout, stdin: StdinRoute::Parent }
    );
    let r = Routes::from_request(1).expect("piped stdout, own stdin");
    assert_eq!(r, Routes { stdout: Route::Pipe, stderr: ErrRoute::Stdout, stdin: StdinRoute::Own });
    let r = Routes::from_request(1 | (1 << 2)).expect("both piped");
    assert_eq!(r, Routes { stdout: Route::Pipe, stderr: ErrRoute::Pipe, stdin: StdinRoute::Own });
    let r = Routes::from_request(2 | (3 << 2) | (1 << 4)).expect("inherited stdout, no stderr");
    assert_eq!(
        r,
        Routes { stdout: Route::Parent, stderr: ErrRoute::Null, stdin: StdinRoute::Parent }
    );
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
    assert!(depth < MAX_HOPS, "depth {depth} against {MAX_HOPS} hops");
}

#[test]
fn only_the_parent_may_drain_a_childs_output() {
    assert_eq!(may_drain(7, Some(7)), Ok(()));
    assert_eq!(may_drain(8, Some(7)), Err(NotTheParent));
    // No record of the child: nobody reads it.
    assert_eq!(may_drain(7, None), Err(NotTheParent));
    // pid 0 is no process, even against a record that names 0.
    assert_eq!(may_drain(0, Some(0)), Err(NotTheParent));
    assert_eq!(may_drain(0, None), Err(NotTheParent));
    for caller in [1u32, 2, 1000, u32::MAX] {
        for parent in [None, Some(0), Some(1), Some(caller), Some(caller.wrapping_add(1))] {
            let ok = may_drain(caller, parent).is_ok();
            assert_eq!(ok, parent == Some(caller), "caller {caller} parent {parent:?}");
        }
    }
}

#[test]
fn only_output_a_process_launched_has_a_reader() {
    assert!(has_reader(Some(7)));
    assert!(has_reader(Some(u32::MAX)));
    // Started by the kernel at boot: no process may drain it.
    assert!(!has_reader(Some(0)));
    // No record of it: nobody reads it either.
    assert!(!has_reader(None));
}

#[test]
fn only_the_output_of_a_launched_leader_outlives_it() {
    assert!(kept_after_end(70, true));
    // A thread: its inbox holds replies, not output.
    assert!(!kept_after_end(70, false));
    // A child of the kernel: no parent will ever drain it.
    assert!(!kept_after_end(0, true));
    assert!(!kept_after_end(0, false));
}
