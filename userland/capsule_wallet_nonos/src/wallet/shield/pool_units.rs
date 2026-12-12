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
//! A typed amount as units of the pool. The unit of an asset follows its
//! decimals as the pool fixes it: 10**9 wei for ETH, 10**(decimals - 9)
//! from 12 decimals up, 1,000 base units below. An amount that is not a
//! whole number of units is refused, never rounded. Pure.

pub const NOT_AN_AMOUNT: &str = "Type an amount, as 0.5 or 12.";
pub const TOO_FINE: &str = "That amount has more places than the pool keeps for this asset.";
pub const TOO_LARGE: &str = "That amount is more than one note of the pool can hold.";

/// The most units one note holds: values stay below 2**61.
const NOTE_MAX: u64 = (1 << 61) - 1;

/// Base units in one unit of the pool, for a token of `decimals`.
pub fn unit_for(decimals: u32) -> u128 {
    if decimals >= 12 {
        10u128.pow(decimals - 9)
    } else {
        1_000
    }
}

fn digits(text: &str) -> Option<u128> {
    (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok())?
}

/// `text` in base units of an asset of `decimals`: digits, at most one
/// point, no more places than the asset has.
pub fn base_units(text: &str, decimals: u32) -> Result<u128, &'static str> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    if part.len() > decimals as usize {
        return Err(TOO_FINE);
    }
    let whole = digits(if whole.is_empty() { "0" } else { whole }).ok_or(NOT_AN_AMOUNT)?;
    let frac = if part.is_empty() { 0 } else { digits(part).ok_or(NOT_AN_AMOUNT)? };
    let scale = 10u128.pow(decimals - part.len() as u32);
    let one = 10u128.checked_pow(decimals).ok_or(TOO_LARGE)?;
    let base = whole.checked_mul(one).and_then(|w| w.checked_add(frac * scale)).ok_or(TOO_LARGE)?;
    if base == 0 {
        return Err(NOT_AN_AMOUNT);
    }
    Ok(base)
}

/// The units of the pool `text` comes to, with its base units.
pub fn units_of(text: &str, decimals: u32) -> Result<(u64, u128), &'static str> {
    let base = base_units(text, decimals)?;
    let unit = unit_for(decimals);
    if base % unit != 0 {
        return Err(TOO_FINE);
    }
    let units = u64::try_from(base / unit).ok().filter(|u| *u <= NOTE_MAX).ok_or(TOO_LARGE)?;
    Ok((units, base))
}
