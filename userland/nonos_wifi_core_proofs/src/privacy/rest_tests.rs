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

//! On a low battery the background scan rests five minutes between sweeps
//! on the channel the last one ended on; with the battery not low it sweeps
//! back to back. A rest begun runs out once the battery is not low, and the
//! scan sends nothing either way. The rule the drivers answer with is libc's.

use core::cell::Cell;

use nonos_wifi_core::regdom::{ScanPlan, WORLD};
use nonos_wifi_core::softmac::scanner::{Scanner, LOW_BATTERY_REST_MS};
use nonos_wifi_core::softmac::Env;

use super::listen_tests::Counting;

#[path = "../../../libc/src/battery_low.rs"]
mod rule;

struct Battery {
    now: Cell<u64>,
    low: Cell<bool>,
}

impl Env for Battery {
    fn now_ms(&self) -> u64 {
        self.now.get()
    }
    fn random(&mut self, out: &mut [u8]) -> bool {
        out.fill(7);
        true
    }
    fn low_battery(&self) -> bool {
        self.low.get()
    }
}

/// Retunes over `ms` of uptime, a step each 10 ms.
fn tunes_over(s: &mut Scanner, r: &mut Counting, env: &Battery, ms: u64) -> usize {
    let (before, until) = (r.tuned, env.now.get() + ms);
    while env.now.get() < until {
        s.step(r, env, WORLD);
        env.now.set(env.now.get() + 10);
    }
    r.tuned - before
}

fn quiet() -> Counting {
    Counting { air: Vec::new(), queue: Vec::new(), tuned: 0, sent: 0 }
}

#[test]
fn a_low_battery_rests_five_minutes_between_sweeps() {
    let (mut s, mut r) = (Scanner::new(), quiet());
    let env = Battery { now: Cell::new(0), low: Cell::new(false) };
    let sweep = tunes_over(&mut s, &mut r, &env, 60_000);
    assert!(sweep > 100, "back to back: {sweep} tunes in a minute");
    env.low.set(true);
    let half_hour = tunes_over(&mut s, &mut r, &env, 30 * 60_000);
    // A sweep of the world domain, then five minutes on one channel: at most
    // seven sweeps' worth of tuning in half an hour, against hundreds.
    let per_sweep = ScanPlan::new(WORLD, true, true).count() as u64;
    let most = (30 * 60_000 / LOW_BATTERY_REST_MS + 1) * (per_sweep + 1);
    assert!((half_hour as u64) <= most, "{half_hour} tunes, at most {most}");
    assert_eq!(r.sent, 0);
}

#[test]
fn the_rest_runs_out_once_the_battery_is_not_low() {
    let (mut s, mut r) = (Scanner::new(), quiet());
    let env = Battery { now: Cell::new(0), low: Cell::new(true) };
    tunes_over(&mut s, &mut r, &env, 60_000);
    env.low.set(false);
    let after = tunes_over(&mut s, &mut r, &env, LOW_BATTERY_REST_MS + 60_000);
    assert!(after > 100, "sweeping again after the rest: {after} tunes");
}

#[test]
fn the_rest_is_the_drivers_five_minutes() {
    assert_eq!(LOW_BATTERY_REST_MS, rule::LOW_BATTERY_REST_MS);
    assert!(rule::battery_low((1 << 8) | 19));
    assert!(!rule::battery_low((1 << 8) | 20));
    assert_eq!(rule::LOW_PERCENT, 20);
}
