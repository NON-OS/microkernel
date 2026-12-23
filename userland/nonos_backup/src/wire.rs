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
use crate::job::{Done, Offer};

pub const OP_SEAL: u16 = 70;
pub const OP_CHECK: u16 = 71;
pub const OP_POLL: u16 = 72;
/// Open a file for the words in it, and, once the person said, store them.
pub const OP_OPEN: u16 = 73;
pub const OP_TAKE: u16 = 74;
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

/// password length u16 | password | file, each inside its bounds.
fn locked_file(p: &[u8]) -> Option<(&[u8], &[u8])> {
    let n = usize::from(u16::from_le_bytes(p.get(..2)?.try_into().ok()?));
    if n == 0 || n > MAX_PASSWORD {
        return None;
    }
    let (password, file) = (p.get(2..2 + n)?, &p[2 + n..]);
    (!file.is_empty() && file.len() <= MAX_FILE).then_some((password, file))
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
    let (password, file) = locked_file(p.get(8..)?)?;
    Some(Check { pid: words(p, 0)?, wallet: words(p, 4)?, password, file })
}

/// pid | password length u16 | password | file.
pub fn open_request(pid: u32, password: &[u8], file: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(6 + password.len() + file.len());
    out.extend_from_slice(&pid.to_le_bytes());
    out.extend_from_slice(&(password.len() as u16).to_le_bytes());
    out.extend_from_slice(password);
    out.extend_from_slice(file);
    out
}

/// The pid, the password and the file.
pub fn parse_open(p: &[u8]) -> Option<(u32, &[u8], &[u8])> {
    let (password, file) = locked_file(p.get(4..)?)?;
    Some((words(p, 0)?, password, file))
}

/// What the person said of the wallet a file holds: `Some` its key's life,
/// from and until, to store it, None to put it away.
/// pid | 1 | now u64 | expires u64, or pid | 0.
pub fn take_request(pid: u32, life: Option<(u64, u64)>) -> Vec<u8> {
    let mut out = Vec::with_capacity(21);
    out.extend_from_slice(&pid.to_le_bytes());
    out.push(u8::from(life.is_some()));
    if let Some((now, until)) = life {
        out.extend_from_slice(&now.to_le_bytes());
        out.extend_from_slice(&until.to_le_bytes());
    }
    out
}

pub fn parse_take(p: &[u8]) -> Option<(u32, Option<(u64, u64)>)> {
    let long = |at: usize| Some(u64::from_le_bytes(p.get(at..at + 8)?.try_into().ok()?));
    let life = match (p.get(4)?, p.len()) {
        (0, 5) => None,
        (1, 21) => Some((long(5)?, long(13)?)),
        _ => return None,
    };
    Some((words(p, 0)?, life))
}

/// What a finished job answers: its code, then the file or the offer when
/// there is one.
pub fn answer(done: &Done) -> Vec<u8> {
    let mut out = alloc::vec![done.code()];
    if let Done::File(f) = done {
        out.extend_from_slice(f);
    }
    if let Done::Offer(o) = done {
        out.extend_from_slice(&o.address);
        out.extend_from_slice(&o.day.to_le_bytes());
        out.push(u8::from(o.tagged));
    }
    out
}

fn read_offer(b: &[u8]) -> Option<Done> {
    let b: &[u8; 25] = b.try_into().ok()?;
    let mut address = [0u8; 20];
    address.copy_from_slice(&b[..20]);
    let day = u32::from_le_bytes([b[20], b[21], b[22], b[23]]);
    Some(Done::Offer(Offer { address, day, tagged: b[24] == 1 }))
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
        8 => read_offer(rest),
        _ => None,
    }
}
