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
 * The account file: which accounts of the phrase are in use, which one is
 * open, which sit on their own hardened branch m/44'/60'/i'/0/0 rather than
 * m/44'/60'/0'/0/i, and which have signed anything, so their public key is
 * known. Version 1, six bytes, is read as every account on the old path
 * with nothing signed. Pure, so the wallet proofs run it on the host.
 */

/* Account 0 and up to seven more: the keyring's share for one owner. */
pub const MAX_ACCOUNTS: u8 = 8;
pub const FILE_LEN: usize = 8;
pub const OLD_LEN: usize = 6;
const MAGIC: [u8; 3] = *b"NXA";

/// The list as kept: bit i of `branched` and `shown` is account i.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct List {
    pub count: u8,
    pub open: u8,
    /// Accounts on their own branch. Account 0 is the same key either way.
    pub branched: u8,
    /// Accounts that signed something, so their public key is public.
    pub shown: u8,
}

pub fn encode(l: &List) -> [u8; FILE_LEN] {
    [MAGIC[0], MAGIC[1], MAGIC[2], 2, l.count, l.open, l.branched, l.shown]
}

/* The list, or nothing for bytes that are not one of either version. */
pub fn decode(bytes: &[u8]) -> Option<List> {
    let l = match bytes {
        [m0, m1, m2, 1, count, open] if [*m0, *m1, *m2] == MAGIC => {
            List { count: *count, open: *open, branched: 0, shown: 0 }
        }
        [m0, m1, m2, 2, count, open, branched, shown] if [*m0, *m1, *m2] == MAGIC => {
            List { count: *count, open: *open, branched: *branched, shown: *shown }
        }
        _ => return None,
    };
    let past = 0xFFu16 << l.count.min(8);
    let ok = (1..=MAX_ACCOUNTS).contains(&l.count)
        && l.open < l.count
        && l.branched & 1 == 0
        && u16::from(l.branched | l.shown) & past == 0;
    ok.then_some(l)
}
