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

//! The battery and AC state last read by the ACPI capsule or from the SMC, for
//! MkBatteryStatus. One word, written whole, so a reader never sees half a
//! report; with the time it was written, so a reader that stopped
//! reporting stops being believed.

use core::sync::atomic::{AtomicU64, Ordering};

/// Bits 0-7 the charge in percent, 0xFF for unknown.
pub const PERCENT_MASK: u64 = 0xFF;
pub const BATTERY_PRESENT: u64 = 1 << 8;
pub const CHARGING: u64 = 1 << 9;
pub const DISCHARGING: u64 = 1 << 10;
pub const AC_ONLINE: u64 = 1 << 11;
/// Set when the platform has an AC adapter whose state was read.
pub const AC_KNOWN: u64 = 1 << 12;
/// The bits above, then bit 13, set when bits 16-31 hold the minutes left
/// (until empty while discharging, until full while charging; clear when
/// firmware gives no rate, or more than one battery is moving, with bits
/// 16-31 then all set while a rate given has not held long enough for a
/// time, capsule_acpi power/steady.rs), then bit
/// 14, set when a battery gave a value no battery has (the charge is then
/// unknown and no minutes are given). Then the machine's heat: bit 15, set
/// when a thermal zone is at or past a mark, and bits 32-39, its degrees
/// Celsius, 0 when none was read (capsule_acpi power/heat.rs). Bit 40 up
/// is refused.
pub const KNOWN_BITS: u64 = 0xFF_FFFF_FFFF;

/// The capsule reads every minute; three missed readings and the report
/// is stale.
const FRESH_MS: u64 = 180_000;

static REPORT: AtomicU64 = AtomicU64::new(0);
static WRITTEN_MS: AtomicU64 = AtomicU64::new(0);

/// Keeps `word`; returns the word it replaced, None for the first report.
pub fn record(word: u64, now_ms: u64) -> Option<u64> {
    let before = REPORT.swap(word, Ordering::AcqRel);
    let was = WRITTEN_MS.swap(now_ms.max(1), Ordering::AcqRel);
    (was != 0).then_some(before)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Battery {
    /// No fresh report: the capsule is not running, or not yet.
    Unreported,
    Absent,
    /// Present, charge unknown.
    Present,
    Percent(u8),
}

/// The whole word while it is fresh, for MkBatteryStatus's state form.
pub fn state(now_ms: u64) -> Option<u64> {
    let at = WRITTEN_MS.load(Ordering::Acquire);
    let fresh = at != 0 && now_ms.saturating_sub(at) <= FRESH_MS;
    fresh.then(|| REPORT.load(Ordering::Acquire) & KNOWN_BITS)
}

pub fn battery(now_ms: u64) -> Battery {
    let Some(w) = state(now_ms) else { return Battery::Unreported };
    match (w & BATTERY_PRESENT != 0, w & PERCENT_MASK) {
        (false, _) => Battery::Absent,
        (true, p) if p <= 100 => Battery::Percent(p as u8),
        (true, _) => Battery::Present,
    }
}
