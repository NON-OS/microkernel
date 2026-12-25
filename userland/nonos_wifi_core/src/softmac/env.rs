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

//! What the station needs of its surroundings beyond the radio.

pub trait Env {
    /// Milliseconds of uptime; a broken clock should read as far in the future.
    fn now_ms(&self) -> u64;
    /// Fill `out` with fresh randomness; false if none was available.
    fn random(&mut self, out: &mut [u8]) -> bool;
    /// Whether the battery is low enough that the background scan rests
    /// between sweeps (`scanner::LOW_BATTERY_REST_MS`). Asked once a sweep;
    /// a driver that cannot tell keeps sweeping.
    fn low_battery(&self) -> bool {
        false
    }
}
