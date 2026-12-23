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

//! What was read of the SMC keys, told where every machine tells it: the
//! battery and external power as the word MkBatteryStatus answers from.
//! What is not known is not told.

use super::smc_battery::report_word;
use super::smc_keys::Key;
use super::smc_value::Value;
use crate::hardware::broker::acpi::power_report;

/// Nothing is kept while no battery is known of; the last report then goes
/// stale by itself.
pub fn battery(got: impl Fn(Key) -> Option<Value>, now_ms: u64) {
    if let Some(word) = report_word(got) {
        power_report::record(word, now_ms);
    }
}
