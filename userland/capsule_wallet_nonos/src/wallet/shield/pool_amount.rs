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
//! Units of the pool as a person reads them: the units times the base
//! units of one, as a decimal of the asset, cut and never rounded up, so a
//! screen never shows more than the account holds. Pure.

use alloc::format;
use alloc::string::String;

use super::pool_view::Holding;

pub const UNREAD: &str = "\u{2013}";

/// `units` of `unit` base units each, for an asset of `decimals`, to at
/// most `places` places. None when the product does not fit.
pub fn shown(units: u64, unit: u128, decimals: u32, places: u32) -> Option<String> {
    let base = u128::from(units).checked_mul(unit)?;
    let one = 10u128.checked_pow(decimals)?;
    let places = places.min(decimals);
    let step = 10u128.pow(decimals - places);
    let (whole, part) = (base / one, (base % one) / step);
    Some(if places == 0 {
        format!("{whole}")
    } else {
        format!("{whole}.{part:0width$}", width = places as usize)
    })
}

/// The balance line of one asset: what can be spent, and what is still
/// waiting to be inserted beside it. A dash until the unit is known.
pub fn line(h: &Holding, decimals: u32, places: u32) -> String {
    let Some(unit) = h.unit else { return String::from(UNREAD) };
    let amount = |units| shown(units, unit, decimals, places);
    match (amount(h.spendable), amount(h.pending)) {
        (Some(have), Some(wait)) if h.pending > 0 => format!("{have} (+{wait} pending)"),
        (Some(have), Some(_)) => have,
        _ => String::from(UNREAD),
    }
}
