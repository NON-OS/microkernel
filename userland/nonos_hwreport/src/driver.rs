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

//! A driver line: which driver service took a PCI function, and whether it
//! came up. The reason a driver failed is one word of a fixed set; any other
//! word is written as `other`, so no text of a log reaches the line.
//!
//! ```text
//! driver <name> <vvvv:dddd> bound
//! driver <name> <vvvv:dddd> failed <spawn-refused|no-device|init-failed|timeout|crashed|other>
//! ```

use crate::parse_fields::{hex, log_ok};
use crate::sink::Sink;

/// The reasons a failed driver line may name, besides `other`.
pub const REASONS: [&[u8]; 5] =
    [b"spawn-refused", b"no-device", b"init-failed", b"timeout", b"crashed"];

/// The reason written for any word outside REASONS.
pub const OTHER: &[u8] = b"other";

/// The longest driver name a line carries.
pub const NAME_MAX: usize = 32;

/// A named PCI driver and the outcome recorded in the boot log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Driver<'a> {
    /// Lifecycle name without the driver prefix.
    pub name: &'a [u8],
    /// PCI vendor identifier.
    pub vendor: u16,
    /// PCI device identifier.
    pub device: u16,
    /// None when the driver came up, else the word for why it did not.
    pub failed: Option<&'a [u8]>,
}

/// `word` when it is one of REASONS, else `other`.
pub fn reason(word: &[u8]) -> &'static [u8] {
    REASONS.iter().copied().find(|r| *r == word).unwrap_or(OTHER)
}

/// One to NAME_MAX bytes of `[a-z0-9_.]`, holding no value the scrub masks.
pub fn name_ok(n: &[u8]) -> bool {
    let ok = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.');
    !n.is_empty() && n.len() <= NAME_MAX && n.iter().all(ok) && log_ok(n)
}

/// The line written to `out`; true if it did not fit or the name is not one.
pub fn line(d: &Driver, out: &mut Sink) -> bool {
    if !name_ok(d.name) {
        return true;
    }
    out.bytes(b"driver ").bytes(d.name).bytes(b" ");
    out.hex(u64::from(d.vendor), 4).bytes(b":").hex(u64::from(d.device), 4);
    match d.failed {
        None => out.bytes(b" bound"),
        Some(w) => out.bytes(b" failed ").bytes(reason(w)),
    };
    out.bytes(b"\n").full()
}

/// A `driver` line after its kind: a name, an id, and `bound`, or `failed`
/// with exactly one reason of the set or `other`.
pub(crate) fn ok(w: &[u8]) -> bool {
    let mut f = w.split(|b| *b == b' ');
    let (Some(name), Some(id), Some(state)) = (f.next(), f.next(), f.next()) else {
        return false;
    };
    let id_ok = id.len() == 9 && id[4] == b':' && hex(&id[..4], 4) && hex(&id[5..], 4);
    let state_ok = match (state, f.next()) {
        (b"bound", None) => true,
        (b"failed", Some(r)) => r == OTHER || REASONS.contains(&r),
        _ => false,
    };
    name_ok(name) && id_ok && state_ok && f.next().is_none()
}
