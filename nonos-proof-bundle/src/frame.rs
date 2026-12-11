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

//! One entry read off the front of the body, and the kind order rule the
//! parser and the writer share.

use crate::{Entry, Kind, Refusal, ENTRY_HEAD};

pub(crate) fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

pub(crate) fn entry(b: &[u8]) -> Result<(Entry<'_>, &[u8]), Refusal> {
    let kind = Kind::from_u16(u16_at(b, 0).ok_or(Refusal::Length)?).ok_or(Refusal::Kind)?;
    let len = u32::from_le_bytes(b.get(2..6).ok_or(Refusal::Length)?.try_into().unwrap_or([0; 4]));
    let end = ENTRY_HEAD.checked_add(len as usize).ok_or(Refusal::Length)?;
    let bytes = b.get(ENTRY_HEAD..end).ok_or(Refusal::Length)?;
    if bytes.is_empty() {
        return Err(Refusal::Length);
    }
    Ok((Entry { kind, bytes }, &b[end..]))
}

/// Kind order and each kind within its bounds, over the kinds in file order.
pub(crate) fn order(kinds: impl Iterator<Item = Kind>) -> Result<(), Refusal> {
    let mut seen = [0usize; 4];
    let mut last = Kind::Device;
    for k in kinds {
        if k < last {
            return Err(Refusal::Order);
        }
        last = k;
        seen[k.code() as usize] += 1;
    }
    let all = [Kind::Device, Kind::Isolation, Kind::Capsule];
    let within = |k: &Kind| (k.bounds().0..=k.bounds().1).contains(&seen[k.code() as usize]);
    if all.iter().all(within) {
        Ok(())
    } else {
        Err(Refusal::Order)
    }
}
