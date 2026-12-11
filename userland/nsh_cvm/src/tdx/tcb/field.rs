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

//! The value forms TCB Info uses: hex strings of a fixed length, small
//! integers, ISO 8601 UTC times, and the status of a level.

use crate::json::Node;
use crate::tdx::advisory::number;
use crate::tdx::policy::TcbGrade;
use crate::x509::time::seconds;
use alloc::vec::Vec;

/// `N` bytes from a hex string of exactly `2N` digits, either case.
pub fn hex<const N: usize>(n: &Node<'_>) -> Option<[u8; N]> {
    hex_bytes(n.str()?)
}

/// `N` bytes from exactly `2N` hex digits, either case.
pub fn hex_bytes<const N: usize>(s: &[u8]) -> Option<[u8; N]> {
    if s.len() != 2 * N {
        return None;
    }
    let mut out = [0u8; N];
    for (o, p) in out.iter_mut().zip(s.chunks_exact(2)) {
        let d = |c: u8| char::from(c).to_digit(16);
        *o = u8::try_from(d(p[0])? * 16 + d(p[1])?).ok()?;
    }
    Some(out)
}

/// An integer member that fits `T`.
pub fn int<T: TryFrom<u64>>(n: &Node<'_>, key: &[u8]) -> Option<T> {
    T::try_from(n.get(key)?.int()?).ok()
}

/// `YYYY-MM-DDTHH:MM:SSZ` as seconds since 1970.
pub fn time(n: &Node<'_>) -> Option<u64> {
    let s = n.str()?;
    let [y0, y1, y2, y3, b'-', m0, m1, b'-', d0, d1, b'T', h0, h1, b':', n0, n1, b':', s0, s1, b'Z'] =
        *s
    else {
        return None;
    };
    seconds(&[y0, y1, y2, y3, m0, m1, d0, d1, h0, h1, n0, n1, s0, s1, b'Z'], false)
}

/// The grade of a `tcbStatus` member: `UpToDate` and `OutOfDate` as such,
/// and any other status, or none, `Unaccepted`.
pub fn grade(n: &Node<'_>) -> TcbGrade {
    match n.get(b"tcbStatus").and_then(Node::str) {
        Some(b"UpToDate") => TcbGrade::UpToDate,
        Some(b"OutOfDate") => TcbGrade::OutOfDate,
        _ => TcbGrade::Unaccepted,
    }
}

/// The advisory numbers in the `advisoryIDs` of a level, none when it has no
/// such member; None for an id not of the `INTEL-SA-<number>` form.
pub fn advisories(n: &Node<'_>) -> Option<Vec<u32>> {
    let Some(ids) = n.get(b"advisoryIDs") else { return Some(Vec::new()) };
    ids.items()?.iter().map(|i| number(i.str()?)).collect()
}

/// The 16 `svn` values of a component list.
pub fn svns(n: &Node<'_>) -> Option<[u8; 16]> {
    let items = n.items()?;
    let mut out = [0u8; 16];
    if items.len() != 16 {
        return None;
    }
    for (o, c) in out.iter_mut().zip(items) {
        *o = int(c, b"svn")?;
    }
    Some(out)
}
