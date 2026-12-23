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
/*
 * The account file: which accounts of the phrase are in use and which one
 * is open; for each account after the first, its index and whether it sits
 * on its own hardened branch m/44'/60'/i'/0/0 or on m/44'/60'/0'/0/i; and
 * which have signed anything, so their public key is known; then the mark of
 * the history file (history/book.rs). Version 1, six bytes, is read as
 * accounts 1, 2, ... on the old path with nothing signed; version 2 has no
 * mark.
 * Pure, so the wallet proofs run it on the host.
 */

/* Account 0 and up to seven more: the keyring's share for one owner. */
pub const MAX_ACCOUNTS: u8 = 8;
/// The highest index the keyring derives (words_own.rs MAX_ACCOUNT_INDEX).
pub const MAX_INDEX: u8 = 127;
pub const FILE_LEN: usize = 7 + 7 + 8;
/// The lengths of version 2 and version 1.
pub const V2_LEN: usize = 7 + 7;
pub const OLD_LEN: usize = 6;
/// The bit of a path byte that says the account is on its own branch.
pub const BRANCH: u8 = 0x80;
const MAGIC: [u8; 3] = *b"NXA";

/// The list as kept. `paths[p - 1]` is the account at place p: its index,
/// with BRANCH set when on its own branch. Bit p of `shown` is place p.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct List {
    pub count: u8,
    pub open: u8,
    pub shown: u8,
    pub paths: [u8; 7],
    pub history: u64,
}

impl List {
    /// The index of the account at `place` and whether it is on a branch.
    pub fn path(&self, place: u8) -> (u8, bool) {
        match place.checked_sub(1).and_then(|p| self.paths.get(usize::from(p))) {
            Some(b) => (b & !BRANCH, b & BRANCH != 0),
            None => (0, false),
        }
    }
}

pub fn encode(l: &List) -> [u8; FILE_LEN] {
    let mut out = [0u8; FILE_LEN];
    out[..7].copy_from_slice(&[MAGIC[0], MAGIC[1], MAGIC[2], 3, l.count, l.open, l.shown]);
    out[7..14].copy_from_slice(&l.paths);
    out[14..].copy_from_slice(&l.history.to_le_bytes());
    out
}

/* The list, or nothing for bytes that are not one of the versions. */
pub fn decode(bytes: &[u8]) -> Option<List> {
    let l = match bytes {
        [m0, m1, m2, 1, count, open] if [*m0, *m1, *m2] == MAGIC => {
            let paths =
                core::array::from_fn(|p| if p + 1 < usize::from(*count) { p as u8 + 1 } else { 0 });
            List { count: *count, open: *open, shown: 0, paths, history: 0 }
        }
        [m0, m1, m2, 2, count, open, shown, rest @ ..] if [*m0, *m1, *m2] == MAGIC => {
            let paths = rest.try_into().ok()?;
            List { count: *count, open: *open, shown: *shown, paths, history: 0 }
        }
        [m0, m1, m2, 3, count, open, shown, rest @ ..] if [*m0, *m1, *m2] == MAGIC => {
            let (paths, mark) = rest.split_first_chunk::<7>()?;
            let history = u64::from_le_bytes(mark.try_into().ok()?);
            List { count: *count, open: *open, shown: *shown, paths: *paths, history }
        }
        _ => return None,
    };
    let used = usize::from(l.count.saturating_sub(1));
    let (live, past) = l.paths.split_at(used.min(7));
    let index_ok = |b: &u8| (1..=MAX_INDEX).contains(&(b & !BRANCH));
    let distinct = live.iter().enumerate().all(|(i, b)| !live[..i].contains(b));
    let ok = (1..=MAX_ACCOUNTS).contains(&l.count)
        && l.open < l.count
        && u16::from(l.shown) >> l.count == 0
        && live.iter().all(index_ok)
        && distinct
        && past.iter().all(|b| *b == 0);
    ok.then_some(l)
}

/// The branch a new account takes: the lowest index no account on its own
/// branch holds. An account of that index on the old path is another key.
pub fn free_branch(accounts: &[(u8, bool)]) -> Option<u8> {
    (1..=MAX_INDEX).find(|&i| !accounts.contains(&(i, true)))
}
