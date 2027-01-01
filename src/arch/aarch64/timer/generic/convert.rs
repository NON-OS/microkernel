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

//! Conversion between counter ticks and nanoseconds, microseconds and
//! milliseconds at the frequency of the counter.

use super::freq::frequency;
use super::scale::scale;

const NANOS: u64 = 1_000_000_000;
const MICROS: u64 = 1_000_000;
const MILLIS: u64 = 1_000;

pub fn nanoseconds_to_ticks(ns: u64) -> u64 {
    scale(ns, NANOS, frequency())
}

pub fn ticks_to_nanoseconds(ticks: u64) -> u64 {
    scale(ticks, frequency(), NANOS)
}

pub fn microseconds_to_ticks(us: u64) -> u64 {
    scale(us, MICROS, frequency())
}

pub fn ticks_to_microseconds(ticks: u64) -> u64 {
    scale(ticks, frequency(), MICROS)
}

pub fn milliseconds_to_ticks(ms: u64) -> u64 {
    scale(ms, MILLIS, frequency())
}

pub fn ticks_to_milliseconds(ticks: u64) -> u64 {
    scale(ticks, frequency(), MILLIS)
}
