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

//! Where the report is written by default: a file in the home directory,
//! `/home/nonos/hwreport-<build>-<n>.txt`, `n` the lowest from 1 that names
//! no file there, so no file is overwritten. NONOS has one person and one
//! home: the Terminal and the desktop both name `/home/nonos`
//! (capsule_terminal term/cwd/home.rs), whatever name the person gave in
//! Settings, and a tool capsule is handed no environment.

/// The home directory of the person running the tool.
pub const HOME: &[u8] = b"/home/nonos";
/// The highest `n` tried before the home directory is called full.
pub const MAX_N: u32 = 9999;
/// The extension of a report file and of a receipt file.
pub const REPORT: &[u8] = b"txt";
pub const RECEIPT: &[u8] = b"receipt";

/// A path, held without allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Path {
    buf: [u8; 96],
    len: usize,
}

impl Path {
    pub fn bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

/// The build word as the report writes it: letters, digits, '.', '-' and
/// '_', at most 40 bytes, else `unknown`.
pub fn build_word(w: &[u8]) -> &[u8] {
    let ok = |b: &u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_');
    if w.is_empty() || w.len() > 40 || !w.iter().all(ok) {
        b"unknown"
    } else {
        w
    }
}

/// `HOME/hwreport-<build>-<n>.<ext>`; `ext` is REPORT or RECEIPT.
pub fn path(build: &[u8], n: u32, ext: &[u8]) -> Path {
    let mut p = Path { buf: [0; 96], len: 0 };
    let mut digits = [0u8; 10];
    let mut at = digits.len();
    let mut v = n;
    while at == digits.len() || v > 0 {
        at -= 1;
        digits[at] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    let ext = if ext == RECEIPT { RECEIPT } else { REPORT };
    let parts: [&[u8]; 7] =
        [HOME, b"/hwreport-", build_word(build), b"-", &digits[at..], b".", ext];
    for part in parts {
        p.buf[p.len..p.len + part.len()].copy_from_slice(part);
        p.len += part.len();
    }
    p
}

/// Why no path was chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPath<E> {
    /// Every `n` up to MAX_N names a file already.
    Full,
    /// The store would not take the file under a free name.
    Store(E),
}

/// The first path from `n` = 1 that `claim` holds. `claim` writes the file
/// only when no file has the name, in one step of the store, and says
/// whether it did: a name taken by another writer at the same moment is
/// passed over, never overwritten. Nothing is asked after a failure.
pub fn free<E>(
    build: &[u8],
    ext: &[u8],
    mut claim: impl FnMut(&[u8]) -> Result<bool, E>,
) -> Result<Path, NoPath<E>> {
    for n in 1..=MAX_N {
        let p = path(build, n, ext);
        if claim(p.bytes()).map_err(NoPath::Store)? {
            return Ok(p);
        }
    }
    Err(NoPath::Full)
}
