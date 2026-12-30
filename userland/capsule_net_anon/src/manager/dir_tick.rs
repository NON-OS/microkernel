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

//! One step of the directory bootstrap, run when nothing else is due.

use crate::directory::authority::REQUIRED_SIGNATURES;
use crate::directory::consensus::is_stale;
use crate::trace;

use super::availability::Why;
use super::availability_rule::down_since;
use super::cert_rule::enough;
use super::dir_certs::sweep as sweep_certs;
use super::dir_join;
use super::dir_load::load;
use super::state::{Bootstrap, Manager};

/*
 * Staged, and each stage retried, because the mixnet transport learned this the
 * expensive way: a stage that fetched once and treated an empty answer as
 * success installed a directory with no gateways in it and refused every send for
 * the life of the boot. Here nothing advances until the stage after it has
 * something real, and Ready is only reached with a path actually drawable.
 *
 * One step of one fetch per turn, and no waiting inside a turn: the turn a
 * fetch waits in is the turn the link, the circuits and every caller of the
 * service do not get.
 */
pub fn tick(state: &mut Manager, now: u64) {
    if super::route_wait::holding(now) {
        return;
    }
    // The rest of the microdescriptors behind a Ready directory, one batch
    // a turn, not held back to the next consensus (ring_rule.rs).
    let ready = state.bootstrap == Bootstrap::Ready;
    if super::ring_rule::widens(ready, state.refreshing, state.dir.micro, state.missing) {
        return dir_join::widen(state);
    }
    if now < state.retry_after {
        return;
    }
    match state.bootstrap {
        Bootstrap::Cold => anchor(state, now),
        Bootstrap::Anchored => load(state, now),
        Bootstrap::Joining => dir_join::tick(state, now),
        Bootstrap::Ready if is_stale(state.fresh_until, now) => {
            trace::say(b"consensus no longer fresh, refetching while it serves");
            state.refreshing = true;
            state.bootstrap = Bootstrap::Anchored;
        }
        Bootstrap::Ready => {}
    }
}

fn anchor(state: &mut Manager, now: u64) {
    let Some(held) = sweep_certs(state, now) else { return };
    let down = held == 0 && super::cold_wait::network_down();
    state.down_since = down_since(state.down_since, down, now);
    if !enough(held, REQUIRED_SIGNATURES) {
        state.last = Some(if held > 0 {
            Why::NoQuorum
        } else if super::cold_wait::network_down() {
            Why::NetworkDown
        } else {
            Why::NoAuthority
        });
        /*
         * Too few for any consensus to pass. Before the lease that is every
         * authority refusing instantly; after it, the ones that failed are
         * asked again. What did anchor is kept, so the next sweep asks only
         * the rest, and it waits rather than spinning.
         */
        if held > 0 {
            let needed = REQUIRED_SIGNATURES as u64;
            trace::say_two(b"authority certs held and needed", held as u64, needed);
        }
        if super::route_wait::after_sweep(held, now) {
            state.retry_after = now;
            return;
        }
        state.retry_after = super::cold_wait::after_sweep(held, now);
        return;
    }
    state.bootstrap = Bootstrap::Anchored;
}
