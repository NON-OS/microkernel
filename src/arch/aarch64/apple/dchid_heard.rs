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

//! Which events of MTP came besides init and a good ready, and which of any kind
//! were dropped, counted by kind. One is said when its count is a power of
//! two, so a flood says at most 32 lines of a kind. Only its kind, its interface,
//! the name of a function called and the status of a ready are kept, never
//! another byte.

use super::dchid_event::{EVENT_CALL, EVENT_GPIO_CMD, EVENT_INIT, EVENT_READY};

/// A request to turn the power of an interface over, 3 bytes.
pub const EVENT_POWER: u8 = 0x43;
const KINDS: [u8; 7] =
    [EVENT_GPIO_CMD, EVENT_CALL, EVENT_POWER, 0xa2, 0xa3, EVENT_INIT, EVENT_READY];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub kind: u8,
    pub iface: Option<u8>,
    /// The function called, when every byte up to its NULs is printable.
    pub name: Option<[u8; 8]>,
    /// What an interface that is ready says went wrong, not 0.
    pub status: Option<u16>,
    pub dropped: bool,
    pub count: u32,
}

/// The status of a ready event, le16 at 2 and 0 when all is well (macOS
/// 26.7.3, 25G342). Asahi Linux reads none, so an event without one is good.
pub fn ready_status(raw: &[u8]) -> u16 {
    let byte = |at: usize| raw.get(at).copied().unwrap_or(0);
    u16::from_le_bytes([byte(2), byte(3)])
}

/// The counts of KINDS, and last of every other kind together: of those
/// taken, and of those dropped.
#[derive(Default)]
pub struct Heard([[u32; 2]; KINDS.len() + 1]);

impl Heard {
    /// Count the event `raw`; what to say of it, if anything.
    pub fn event(&mut self, raw: &[u8], dropped: bool) -> Option<Note> {
        let kind = *raw.first()?;
        let status = Some(ready_status(raw)).filter(|&s| kind == EVENT_READY && s != 0);
        if !dropped && status.is_none() && matches!(kind, EVENT_INIT | EVENT_READY) {
            return None;
        }
        let at = KINDS.iter().position(|&k| k == kind).unwrap_or(KINDS.len());
        let count = &mut self.0[at][usize::from(dropped)];
        *count = count.saturating_add(1);
        let iface = match kind {
            EVENT_GPIO_CMD | EVENT_READY => raw.get(1),
            EVENT_CALL | EVENT_POWER => raw.get(2),
            EVENT_INIT => raw.get(3),
            _ => None,
        };
        count.is_power_of_two().then(|| Note {
            kind,
            iface: iface.copied(),
            name: (kind == EVENT_CALL).then(|| printable(raw)).flatten(),
            status,
            dropped,
            count: *count,
        })
    }
}

fn printable(raw: &[u8]) -> Option<[u8; 8]> {
    let name: [u8; 8] = raw.get(4..12)?.try_into().ok()?;
    let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
    let good = end > 0 && name[..end].iter().all(u8::is_ascii_graphic);
    (good && name[end..].iter().all(|&b| b == 0)).then_some(name)
}
