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

//! The piece of a file as the tar of an image member carries it: the pax record
//! `NONOS.piece=<number> <count> <at> <whole> <digest>` before the entry,
//! the digest as 32 lower-case hex digits (nonos_linux_pack Piece). A
//! value that does not read whole is no piece, and the entry is refused
//! where it is packed (nonos_linux_pack holds a piece to its place).

use nonos_linux_pack::Piece;

pub const KEY: &[u8] = b"NONOS.piece";

pub fn piece(value: &[u8]) -> Option<Piece> {
    let mut words = value.split(|b| *b == b' ');
    let mut next = || words.next().filter(|w| !w.is_empty());
    let (number, count) = (decimal(next()?)?, decimal(next()?)?);
    let (at, whole, hex) = (decimal(next()?)?, decimal(next()?)?, next()?);
    if next().is_some() || hex.len() != 32 {
        return None;
    }
    let mut id = [0u8; 16];
    for (i, pair) in hex.chunks_exact(2).enumerate() {
        id[i] = (digit(pair[0])? << 4) | digit(pair[1])?;
    }
    let small = |n: u64| u16::try_from(n).ok();
    Some(Piece { number: small(number)?, count: small(count)?, at, whole, id })
}

/// A decimal with no sign, no leading zero but `0` itself, inside a u64.
fn decimal(text: &[u8]) -> Option<u64> {
    if text.len() > 1 && text[0] == b'0' {
        return None;
    }
    text.iter().try_fold(0u64, |v, b| match b {
        b'0'..=b'9' => v.checked_mul(10)?.checked_add(u64::from(b - b'0')),
        _ => None,
    })
}

fn digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}
