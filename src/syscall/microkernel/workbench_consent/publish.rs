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

//! The publish ask of the keyring and its collection: a release read from
//! the caller, its app name held to what the strip shows verbatim.

use super::super::errnos::{ERRNO_FAULT, ERRNO_INVAL};
use super::errno::{asked, errno};
use crate::security::workbench::ask::{self, app_named, Widening, MAX_APP};

/// The release record at ASK_PUBLISH: digest, nonce, release id (LE), and
/// one byte, 1 when the keyring bound a receipt quoted at publish, else 0.
pub const RELEASE_LEN: usize = 57;
/// The binding at APPLY_PUBLISH: digest, nonce.
pub const BINDING_LEN: usize = 48;

pub(super) fn read<const N: usize>(ptr: u64) -> Result<[u8; N], i64> {
    let mut out = [0u8; N];
    if ptr == 0
        || crate::usercopy::validate_user_read(ptr, N).is_err()
        || crate::usercopy::copy_from_user(ptr, &mut out).is_err()
    {
        return Err(ERRNO_FAULT);
    }
    Ok(out)
}

fn split(raw: &[u8]) -> ([u8; 32], [u8; 16]) {
    let (mut digest, mut nonce) = ([0u8; 32], [0u8; 16]);
    digest.copy_from_slice(&raw[..32]);
    nonce.copy_from_slice(&raw[32..48]);
    (digest, nonce)
}

/// The app named at `name`, held to what the strip shows verbatim
/// (ask::app_named), into `app`; its length.
pub(super) fn app_from(name: u64, name_len: u64, app: &mut [u8; MAX_APP]) -> Result<usize, i64> {
    if name == 0 || name_len == 0 || name_len > MAX_APP as u64 {
        return Err(ERRNO_INVAL);
    }
    let mut typed = [0u8; MAX_APP];
    let len = name_len as usize;
    if crate::usercopy::validate_user_read(name, len).is_err()
        || crate::usercopy::copy_from_user(name, &mut typed[..len]).is_err()
    {
        return Err(ERRNO_FAULT);
    }
    app_named(&typed[..len], app).ok_or(ERRNO_INVAL)
}

/// ASK_PUBLISH: the release at `rec`, for the app named at `name`.
pub(super) fn ask_publish(asker: u32, rec: u64, name: u64, name_len: u64) -> i64 {
    let mut app = [0u8; MAX_APP];
    let n = match app_from(name, name_len, &mut app) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let raw = match read::<RELEASE_LEN>(rec) {
        Ok(r) => r,
        Err(e) => return e,
    };
    let (digest, nonce) = split(&raw);
    let mut word = [0u8; 8];
    word.copy_from_slice(&raw[48..56]);
    let release = u64::from_le_bytes(word);
    let quoted = match raw[56] {
        0 => false,
        1 => true,
        _ => return ERRNO_INVAL,
    };
    asked(ask::ask(asker, Widening::Publish { release, digest, nonce, quoted }, &app[..n]))
}

/// APPLY_PUBLISH: collect `ticket` for the digest and nonce at `binding`.
pub(super) fn apply_publish(asker: u32, ticket: u64, binding: u64) -> i64 {
    let raw = match read::<BINDING_LEN>(binding) {
        Ok(r) => r,
        Err(e) => return e,
    };
    let (digest, nonce) = split(&raw);
    match ask::apply_publish(asker, ticket, &digest, &nonce) {
        Ok(v) => v as i64,
        Err(e) => errno(e),
    }
}
