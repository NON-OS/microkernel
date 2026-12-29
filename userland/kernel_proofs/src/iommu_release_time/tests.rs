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

//! A release is timed in its three steps and said only past `SLOW_MS`, from
//! the clock read where each step ends.

use super::release_time::{Took, SLOW_MS};

const UNMAP: &str = include_str!("../../../../src/arch/x86_64/iommu/device/unmap_device.rs");

#[test]
fn each_step_is_timed_from_the_one_before() {
    let took = Took::between(1_000, 1_030, 1_031, 1_500);
    assert_eq!((took.lock_ms, took.context_ms, took.invalidate_ms), (30, 1, 469));
    assert_eq!(took.total(), 500);
    assert!(took.slow());
    assert_eq!(Took::between(10, 5, 4, 3).total(), 0, "a clock that went back is no time");
}

#[test]
fn only_a_release_past_the_bound_is_said() {
    assert_eq!(SLOW_MS, 100);
    assert!(!Took::between(0, 40, 60, SLOW_MS).slow(), "at the bound");
    assert!(Took::between(0, 40, 60, SLOW_MS + 1).slow());
    assert!(Took::between(0, SLOW_MS + 1, SLOW_MS + 1, SLOW_MS + 1).slow(), "the wait alone");
}

// The clock is read before the state is waited for, once it is held, once
// the entry is cleared and once the units are invalidated; the line is said
// before an invalidation error ends the release.
#[test]
fn the_release_reads_the_clock_at_each_step() {
    let at = |s: &str| UNMAP.find(s).unwrap_or_else(|| panic!("{s}"));
    let began = at("let began = crate::time::timestamp_millis();");
    let lock = at("let mut state = STATE.lock();");
    let held = at("let held = crate::time::timestamp_millis();");
    let clear = at("clear_context(source)?;");
    let cleared = at("let cleared = crate::time::timestamp_millis();");
    let dropped = at("let dropped = invalidate_all_units();");
    let took = at("Took::between(began, held, cleared, crate::time::timestamp_millis())");
    let said = at("say_slow(bus, device, function, &took);");
    let ended = at("dropped?;");
    assert!(began < lock && lock < held && held < clear && clear < cleared);
    assert!(cleared < dropped && dropped < took && took < said && said < ended);
    assert!(UNMAP.contains("if took.slow() {"));
}
