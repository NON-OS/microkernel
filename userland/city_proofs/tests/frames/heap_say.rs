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

//! The City's heap line (capsule_city/src/city/heap_say.rs): said once each
//! five minutes, growth counted from the first line of minute 30 or more,
//! and growth counted below zero when the heap gives back.

use crate::city::heap_say::HeapSay;

const MIN: u64 = 60_000;

/// Every line said over `minutes`, a frame each second, with the heap at
/// `used(ms)` bytes.
fn said(minutes: u64, used: impl Fn(u64) -> usize) -> Vec<String> {
    let mut say = HeapSay::default();
    (0..=minutes * 60).filter_map(|s| say.at(s * 1000, used(s * 1000))).collect()
}

#[test]
fn once_each_five_minutes() {
    let lines = said(60, |_| 4 << 20);
    let minutes: Vec<_> = lines.iter().map(|l| l.split(' ').nth(2).unwrap().to_owned()).collect();
    let want: Vec<_> = (0..=12).map(|i| (i * 5).to_string()).collect();
    assert_eq!(minutes, want);
    assert_eq!(lines[0], "[CITY-HEAP] minute 0 used_kb=4096\n");
    assert_eq!(lines[6], "[CITY-HEAP] minute 30 used_kb=4096 grew_kb=0\n");
}

#[test]
fn growth_from_minute_thirty() {
    // 1 KiB a minute; the line at 60 says the 30 grown since 30, not the 60
    // since the City opened.
    let lines = said(60, |ms| (100 + (ms / MIN) as usize) << 10);
    assert_eq!(lines[12], "[CITY-HEAP] minute 60 used_kb=160 grew_kb=30\n");
    // A heap that gives back says a growth below zero.
    let lines = said(60, |ms| (500 - (ms / MIN) as usize) << 10);
    assert_eq!(lines[12], "[CITY-HEAP] minute 60 used_kb=440 grew_kb=-30\n");
}

#[test]
fn a_minute_missed_is_said_at_the_next_frame() {
    // No frame from minute 28 to 33: the frame at 33 says 33 and counts
    // from there, and the next line is still minute 35.
    let mut say = HeapSay::default();
    let at = |say: &mut HeapSay, m: u64| say.at(m * MIN, 64 << 10);
    assert!(at(&mut say, 0).is_some());
    assert!(at(&mut say, 27).is_some());
    assert_eq!(at(&mut say, 33).unwrap(), "[CITY-HEAP] minute 33 used_kb=64 grew_kb=0\n");
    assert!(at(&mut say, 34).is_none());
    assert!(at(&mut say, 35).unwrap().starts_with("[CITY-HEAP] minute 35 "));
}
