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

//! Parse the slot, metadata and digest fields of a transcript.

use crate::measure::Slot;

pub(super) fn slot(f: &[&str]) -> Option<Slot> {
    match f {
        ["kernel", h] => Some(Slot::Kernel(hex32(h).ok()?)),
        ["bootloader", h] => Some(Slot::Bootloader(hex32(h).ok()?)),
        ["capsule", h, "caps", c] => {
            let c = c.strip_prefix("0x")?;
            if c.is_empty() || c.len() > 16 || !c.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            Some(Slot::Capsule(hex32(h).ok()?, u64::from_str_radix(c, 16).ok()?))
        }
        _ => None,
    }
}

pub(super) fn number(s: &str) -> Option<u64> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok())?
}

pub(super) fn once(seen: &mut bool, at: usize, key: &str, ok: bool) -> Result<(), String> {
    if std::mem::replace(seen, true) {
        return Err(format!("line {at}: {key} given twice"));
    }
    ok.then_some(()).ok_or_else(|| format!("line {at}: a {key} the gates do not use"))
}

pub(super) fn set<T>(
    slot: &mut Option<T>,
    at: usize,
    key: &str,
    v: Result<T, String>,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("line {at}: {key} given twice"));
    }
    *slot = Some(v.map_err(|e| format!("line {at}: {e}"))?);
    Ok(())
}

/// 32 bytes as 64 hex digits, lower or upper case.
pub fn hex32(s: &str) -> Result<[u8; 32], String> {
    let b = s.as_bytes();
    if b.len() != 64 {
        return Err(format!("{s:?} is not 64 hex digits"));
    }
    let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        let (hi, lo) = (digit(b[2 * i]), digit(b[2 * i + 1]));
        *o = hi.zip(lo).map(|(h, l)| h * 16 + l).ok_or_else(|| format!("{s:?} is not hex"))?;
    }
    Ok(out)
}
