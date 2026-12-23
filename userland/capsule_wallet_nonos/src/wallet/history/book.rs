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

//! When the sealed file is written, trusted and forgotten. The number of
//! the last one written is kept in the wallet's account file too (the mark),
//! written after it: a history with a lower number is an older copy, and is
//! said to be one instead of shown. Both files put back together from the
//! same day cannot be told from a disk of that day. Pure but for the shelf.

use alloc::vec::Vec;

use nonos_seal::NONCE_LEN;

use super::file::{body, opened, sealed, Rows, FILE_LEN};

/// The bit of the mark that says the history was forgotten: no file is owed.
const FORGOTTEN: u64 = 1 << 63;

/// Where the file and the mark are kept.
pub trait Shelf {
    /// Whether this boot keeps anything past power off.
    fn keeps(&self) -> bool;
    /// The file: its bytes, empty when there is none; None for no answer.
    fn read(&mut self) -> Option<Vec<u8>>;
    fn write(&mut self, file: &[u8]) -> bool;
    fn mark(&mut self, mark: u64) -> bool;
    fn nonce(&mut self) -> Option<[u8; NONCE_LEN]>;
}

/// Why the history on the disk is not the one shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Amiss {
    /// A copy from before the last one written here.
    Older,
    /// One was written, and none is there.
    Missing,
    /// It does not open for this wallet.
    Broken,
}

pub const fn number(mark: u64) -> u64 {
    mark & !FORGOTTEN
}

/// The rows on the shelf and the mark that stands from now on, or why none
/// are taken. None when the shelf did not answer: ask again.
pub fn take(
    shelf: &mut impl Shelf,
    key: &[u8; 32],
    me: &[u8; 20],
    mark: u64,
    now_ms: i64,
) -> Option<(u64, Result<Rows, Amiss>)> {
    let file = shelf.read()?;
    if file.iter().all(|b| *b == 0) {
        let owed = number(mark) != 0 && mark & FORGOTTEN == 0;
        let since = if mark & FORGOTTEN != 0 { number(mark) } else { 0 };
        let none = Ok(Rows { since, ..Rows::default() });
        return Some((mark, if owed { Err(Amiss::Missing) } else { none }));
    }
    Some(match opened(key, me, &file, now_ms) {
        None => (mark, Err(Amiss::Broken)),
        Some((n, _)) if n < number(mark) => (mark, Err(Amiss::Older)),
        Some((n, rows)) => (n, Ok(rows)),
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wrote {
    Done,
    /// This boot keeps nothing, so nothing was written.
    Nothing,
    Failed,
}

/// Seal `rows` under the next number and write them, the mark after.
pub fn put(
    shelf: &mut impl Shelf,
    key: &[u8; 32],
    me: &[u8; 20],
    mark: &mut u64,
    rows: &Rows,
) -> Wrote {
    if !shelf.keeps() {
        return Wrote::Nothing;
    }
    let next = number(*mark) + 1;
    let Some(nonce) = shelf.nonce() else { return Wrote::Failed };
    let file = sealed(key, &nonce, me, &body(rows, next));
    if file.len() != FILE_LEN || !shelf.write(&file) {
        return Wrote::Failed;
    }
    *mark = next;
    match shelf.mark(next) {
        true => Wrote::Done,
        false => Wrote::Failed,
    }
}

/// Take the file off the shelf: zeros in its place, whose old bytes the
/// store wipes, and a mark no copy of it reaches: the day of it, `now_s`,
/// which every number after it is above. Allowed on a boot that
/// keeps nothing. False when a file may still be there.
pub fn forget(shelf: &mut impl Shelf, mark: &mut u64, now_s: u64) -> bool {
    let Some(file) = shelf.read() else { return false };
    if file.iter().any(|b| *b != 0) && !shelf.write(&alloc::vec![0u8; file.len()]) {
        return false;
    }
    *mark = (number(*mark) + 1).max(now_s & !FORGOTTEN) | FORGOTTEN;
    let _ = shelf.mark(*mark);
    true
}
