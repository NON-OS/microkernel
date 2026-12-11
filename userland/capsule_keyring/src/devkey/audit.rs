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
//! One serial line per decision: the key id, the digest of what was
//! asked, the caller and the answer. Never a key byte.

use alloc::format;
use alloc::string::String;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// How much of a key id a line names: enough to tell keys apart, not the
/// whole id of a key that names one app of one machine.
pub const ID_SHOWN: usize = 8;

/// `asked` is the app, its release and the digest of its proposal, for a
/// publish.
pub fn line(
    key_id: &[u8; 32],
    asked: Option<(&str, &str, &[u8; 32])>,
    caller: &[u8],
    pid: u32,
    said: &str,
) -> String {
    let what = asked
        .map_or(String::from("key"), |(a, r, d)| format!("app {a} release {r} digest {}", hex(d)));
    let caller = core::str::from_utf8(caller).unwrap_or("?");
    format!(
        "[KEYRING] dev key {} {what} caller {caller} pid {pid}: {said}",
        hex(&key_id[..ID_SHOWN])
    )
}
