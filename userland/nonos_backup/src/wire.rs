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

//! The keyring ops of the backup, as both ends write and read them. Seal
//! and check start a job and answer at once; poll answers that the job is
//! still running, or with what it came to, to the program that started it.

use alloc::vec::Vec;

use crate::format::{Refused, FINGERPRINT_LEN, HEADER_LEN, MAX_WORDS_LEN, TAG_LEN};
use crate::job::Done;

pub const OP_SEAL: u16 = 70;
pub const OP_CHECK: u16 = 71;
pub const OP_POLL: u16 = 72;
/// The longest password taken, in bytes.
pub const MAX_PASSWORD: usize = 256;
/// The longest file a check is asked of.
pub const MAX_FILE: usize = HEADER_LEN + MAX_WORDS_LEN + TAG_LEN;

pub struct Seal<'a> {
    pub pid: u32,
    pub wallet: u32,
    pub fingerprint: [u8; FINGERPRINT_LEN],
    pub password: &'a [u8],
}

pub struct Check<'a> {
    pub pid: u32,
    pub wallet: u32,
    pub password: &'a [u8],
    pub file: &'a [u8],
}

fn words(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// pid | wallet | fingerprint | password.
pub fn seal_request(s: &Seal) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + s.password.len());
    out.extend_from_slice(&s.pid.to_le_bytes());
    out.extend_from_slice(&s.wallet.to_le_bytes());
    out.extend_from_slice(&s.fingerprint);
    out.extend_from_slice(s.password);
    out
}

pub fn parse_seal(p: &[u8]) -> Option<Seal<'_>> {
    let password = p.get(12..)?;
    if password.is_empty() || password.len() > MAX_PASSWORD {
        return None;
    }
    let fingerprint = p[8..12].try_into().ok()?;
    Some(Seal { pid: words(p, 0)?, wallet: words(p, 4)?, fingerprint, password })
}

/// pid | wallet | password length u16 | password | file.
pub fn check_request(c: &Check) -> Vec<u8> {
    let mut out = Vec::with_capacity(10 + c.password.len() + c.file.len());
    out.extend_from_slice(&c.pid.to_le_bytes());
    out.extend_from_slice(&c.wallet.to_le_bytes());
    out.extend_from_slice(&(c.password.len() as u16).to_le_bytes());
    out.extend_from_slice(c.password);
    out.extend_from_slice(c.file);
    out
}

pub fn parse_check(p: &[u8]) -> Option<Check<'_>> {
    let n = usize::from(u16::from_le_bytes(p.get(8..10)?.try_into().ok()?));
    if n == 0 || n > MAX_PASSWORD {
        return None;
    }
    let password = p.get(10..10 + n)?;
    let file = &p[10 + n..];
    if file.is_empty() || file.len() > MAX_FILE {
        return None;
    }
    Some(Check { pid: words(p, 0)?, wallet: words(p, 4)?, password, file })
}

/// What a finished job answers: its code, then the file when there is one.
pub fn answer(done: &Done) -> Vec<u8> {
    let mut out = alloc::vec![done.code()];
    if let Done::File(f) = done {
        out.extend_from_slice(f);
    }
    out
}

pub fn read_answer(b: &[u8]) -> Option<Done> {
    let (code, rest) = b.split_first()?;
    let refused = |r| (rest.is_empty()).then_some(Done::Refused(r));
    match code {
        0 if !rest.is_empty() && rest.len() <= MAX_FILE => Some(Done::File(rest.to_vec())),
        1 if rest.is_empty() => Some(Done::Same),
        2 if rest.is_empty() => Some(Done::Other),
        3 => refused(Refused::NotABackup),
        4 => refused(Refused::Version),
        5 => refused(Refused::Damaged),
        6 => refused(Refused::Locked),
        7 if rest.is_empty() => Some(Done::Failed),
        _ => None,
    }
}
