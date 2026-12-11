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

use super::plan::{count, next_fire, on_fire, overdue, sooner, EARLY_NS, NS_PER_MS, SOONEST_NS};

const PERIOD: u64 = 10 * NS_PER_MS;

#[test]
fn a_firing_before_the_tick_is_only_a_wake_and_keeps_the_tick() {
    assert_eq!(on_fire(16 * NS_PER_MS, 20 * NS_PER_MS, PERIOD), (false, 20 * NS_PER_MS));
}

#[test]
fn the_tick_keeps_its_period_from_where_it_was_due() {
    assert_eq!(on_fire(20 * NS_PER_MS, 20 * NS_PER_MS, PERIOD), (true, 30 * NS_PER_MS));
    // Late by 1 ms, the next tick is still on the 10 ms grid: no drift.
    assert_eq!(on_fire(21 * NS_PER_MS, 20 * NS_PER_MS, PERIOD), (true, 30 * NS_PER_MS));
    // A hair early, within the slack of the calibration, is the tick.
    assert!(on_fire(20 * NS_PER_MS - EARLY_NS, 20 * NS_PER_MS, PERIOD).0);
    assert!(!on_fire(20 * NS_PER_MS - EARLY_NS - 1, 20 * NS_PER_MS, PERIOD).0);
}

#[test]
fn a_tick_missed_by_more_than_a_period_runs_once() {
    assert_eq!(on_fire(55 * NS_PER_MS, 20 * NS_PER_MS, PERIOD), (true, 65 * NS_PER_MS));
}

#[test]
fn the_timer_fires_for_whichever_is_sooner() {
    let now = 4 * NS_PER_MS;
    assert_eq!(next_fire(now, 10 * NS_PER_MS, Some(7)), 7 * NS_PER_MS);
    assert_eq!(next_fire(now, 10 * NS_PER_MS, Some(12)), 10 * NS_PER_MS);
    assert_eq!(next_fire(now, 10 * NS_PER_MS, None), 10 * NS_PER_MS);
    // A deadline already passed fires at once, never in the past.
    assert_eq!(next_fire(now, 10 * NS_PER_MS, Some(3)), now + SOONEST_NS);
    assert_eq!(next_fire(now, u64::MAX, Some(u64::MAX)), u64::MAX);
}

#[test]
fn a_frame_paced_every_16_ms_wakes_at_16_not_20() {
    // Sixteen milliseconds a frame for one second, on a 10 ms tick.
    let (mut now, mut tick, mut frames, mut wake_ms) = (0u64, PERIOD, 0u32, 16u64);
    while now < 1_000 * NS_PER_MS {
        now = next_fire(now, tick, Some(wake_ms));
        tick = on_fire(now, tick, PERIOD).1;
        if now >= wake_ms * NS_PER_MS {
            assert_eq!(now, wake_ms * NS_PER_MS, "woke late");
            frames += 1;
            wake_ms += 16;
        }
    }
    assert_eq!(frames, 62, "every 16 ms over a second");
}

#[test]
fn only_a_sooner_sleeper_rearms() {
    assert!(sooner(15, 16 * NS_PER_MS));
    assert!(!sooner(16, 16 * NS_PER_MS));
    assert!(!sooner(u64::MAX, u64::MAX));
}

#[test]
fn the_count_never_fires_early_and_fits_the_register() {
    // 62_500 ticks a millisecond is a 1 GHz bus divided by 16.
    assert_eq!(count(NS_PER_MS, 62_500), 62_500);
    assert_eq!(count(1, 62_500), 1);
    assert_eq!(count(0, 62_500), 1);
    assert_eq!(count(1_001, 1_000), 2);
    assert_eq!(count(u64::MAX, 62_500), u32::MAX);
}

#[test]
fn a_timer_a_period_past_its_firing_is_armed_again() {
    let armed = 20 * NS_PER_MS;
    assert!(!overdue(armed, armed, PERIOD), "on time");
    assert!(!overdue(armed + PERIOD, armed, PERIOD), "a period late is still a late tick");
    assert!(overdue(armed + PERIOD + 1, armed, PERIOD), "past that it will never fire");
    assert!(!overdue(u64::MAX, u64::MAX, PERIOD), "an unarmed timer is not overdue");
}
