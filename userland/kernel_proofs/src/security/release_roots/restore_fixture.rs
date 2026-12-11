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

//! A table and sealed lists for the restore rule (restore_rule.rs), with a
//! keyed BLAKE3 standing in for the HMAC of the kernel: the rule takes the
//! seal it is given, so any keyed hash shows what it does with it.

use super::release_rule::{Pin, APP_MAX};
use super::restore_rule::SEAL_LEN;
use super::sealed_rule::{encode, BODY_LEN};
use super::table::{Table, TABLE};

pub const CEILING: u64 = 1 | 1 << 3 | 1 << 4 | 1 << 6;
const KEY: [u8; 32] = [0x5A; 32];

pub fn printable(raw: &[u8]) -> bool {
    raw.iter().all(|b| (b' '..=b'~').contains(b) && *b != b'"' && *b != b'\\')
}

pub fn pin(i: u8) -> Pin {
    let mut app = [0u8; APP_MAX];
    app[..4].copy_from_slice(&[b'a', b'p', b'p', b'a' + i]);
    Pin { caps: CEILING, release: u64::from(i) << 40 | 3, app, app_len: 4 }
}

/// The root of entry `i` of a list; never one `held` gives.
pub fn root(i: u8) -> [u8; 32] {
    [0x80 | i; 32]
}

/// A root a test holds in the table before the restore.
pub fn held(i: u8) -> [u8; 32] {
    [i + 1; 32]
}

pub fn entries(n: u8) -> Vec<([u8; 32], Pin)> {
    (0..n).map(|i| (root(i), pin(i))).collect()
}

pub fn seal(body: &[u8]) -> [u8; SEAL_LEN] {
    *blake3::keyed_hash(&KEY, body).as_bytes()
}

/// A list of `n` roots under generation 7, its seal after it.
pub fn sealed(n: u8) -> Vec<u8> {
    let body = encode(7, &entries(n)).expect("a list the table may hold");
    let mut out = body.to_vec();
    out.extend_from_slice(&seal(&body));
    out
}

/// What op 14 computes before the rule: the seal of the body it was given.
pub fn want(list: &[u8]) -> [u8; SEAL_LEN] {
    seal(&list[..BODY_LEN.min(list.len())])
}

pub fn empty() -> Table {
    let t = Table { roots: TABLE.lock().roots };
    assert!(t.roots.iter().all(|s| !s.used), "the kernel table starts empty");
    t
}

/// Every slot as (root, used, pin), to show a refusal changed nothing.
pub fn snapshot(t: &Table) -> Vec<([u8; 32], bool, Option<Pin>)> {
    t.roots.iter().map(|s| (s.root, s.used, s.pin)).collect()
}
