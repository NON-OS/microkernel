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
//! The lab card's PCI location, as the lab profile names it: the rule, pure,
//! so kernel_proofs mounts this file and holds the parse to it.
//!
//! A location is `bus:device.function`, with an optional `segment:` before
//! it, all in hex: `00:04.0`, `0000:00:04.0`. The device is below 32 and the
//! function below 8, as PCI has them. Anything else is not a location.

/// segment, bus, device, function.
pub(crate) type Bdf = (u16, u8, u8, u8);

/// The location `text` names, or None.
pub(crate) fn parse_bdf(text: &str) -> Option<Bdf> {
    let hex = |s: &str, max: usize| -> Option<u32> {
        let ok = !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_hexdigit());
        ok.then(|| u32::from_str_radix(s, 16).ok()).flatten()
    };
    let (head, function) = text.rsplit_once('.')?;
    let mut parts = head.split(':').collect::<Vec<_>>();
    let segment = match parts.len() {
        3 => hex(parts.remove(0), 4)?,
        2 => 0,
        _ => return None,
    };
    let bus = hex(parts[0], 2)?;
    let device = hex(parts[1], 2)?;
    let function = hex(function, 1)?;
    if device >= 32 || function >= 8 {
        return None;
    }
    Some((segment as u16, bus as u8, device as u8, function as u8))
}
