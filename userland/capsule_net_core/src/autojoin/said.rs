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

//! One line on the serial log from a fixed head and a reason. The kernel
//! takes each debug write as a line of its own, so a head, its reason and
//! the newline written apart came out as three lines. Kept free of the
//! kernel so the host proofs include it unchanged.

/// The longest line said: the head, the longest reason, the newline.
pub const LINE_MAX: usize = 160;

/// `head` then `why` then a newline, in `buf`, `why` cut to fit.
pub fn compose<'a>(buf: &'a mut [u8; LINE_MAX], head: &[u8], why: &[u8]) -> &'a [u8] {
    let head = &head[..head.len().min(LINE_MAX - 1)];
    let why = &why[..why.len().min(LINE_MAX - 1 - head.len())];
    let n = head.len() + why.len();
    buf[..head.len()].copy_from_slice(head);
    buf[head.len()..n].copy_from_slice(why);
    buf[n] = b'\n';
    &buf[..=n]
}

/// Why a saved hidden network was not joined when the driver did not hear
/// it: its beacons carry no name, so only a probe naming it is answered, and
/// a wrong name looks the same on the air as a network out of range.
pub const HIDDEN_UNHEARD: &[u8] =
    b"The hidden network did not answer when named; check its name, and that it is in range";

/// The join code said by the driver.
const UNHEARD: i32 = -2;

/// The reason a failed join of a saved network is said with: `text`, the
/// words for `code`, unless a hidden network was not heard, which says so.
/// Never the network's name or its passphrase.
pub fn join_reason(code: i32, hidden: bool, text: &'static str) -> &'static [u8] {
    if hidden && code == UNHEARD {
        HIDDEN_UNHEARD
    } else {
        text.as_bytes()
    }
}
