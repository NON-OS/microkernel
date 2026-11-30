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

//! The credential ops on the keyring's wire.
//!
//! Every request starts with the caller's pid (which the keyring holds to
//! the pid the kernel stamped). Fields are length-prefixed: `s` is a u8
//! length, `l` a u16 length, integers little-endian. A frame with any byte
//! past its last field, or short of it, is refused. Replies carry a status
//! (0, or a negative `E_*` below) and, on success, the body given here.
//!
//! Two answers carry a body on E_SEAL, when the keyring cannot seal (no
//! TPM, or no entropy). ENROL answers `slot u8, generation u32` and no
//! blobs: the entry is held for this boot only and nothing is to be kept.
//! REMOVE answers no blob: the entry is gone from the table all the same,
//! and the shell deletes that entry's kept blob, so it cannot load again
//! next boot under the index the shell still holds.
//!
//! | op | caller | request after pid | reply body |
//! |---|---|---|---|
<<<<<<< HEAD
//! | 40 INDEX   | desktop_shell | has u8, index blob (l) if has = 1 | none |
//! | 41 ENROL   | desktop_shell | expiry u32, host s, prefix l, user s, token l | slot u8, generation u32, entry blob l, index blob l |
//! | 42 LOAD    | desktop_shell | entry blob (l) | slot u8 |
//! | 43 REMOVE  | desktop_shell | slot u8, generation u32 | index blob l |
//! | 45 LIST    | desktop_shell | none | count u8, then per entry: slot u8, generation u32, enrolled u32, expiry u32, host s, prefix l, user s |
=======
//! | 40 INDEX   | desktop_shell | has u8, index blob (l) if has = 1 | none |
//! | 41 ENROL   | desktop_shell | expiry u32, host s, prefix l, user s, token l | slot u8, generation u32, entry blob l, index blob l |
//! | 42 LOAD    | desktop_shell | entry blob (l) | slot u8 |
//! | 43 REMOVE  | desktop_shell | slot u8, generation u32 | index blob l |
//! | 45 LIST    | desktop_shell | none | count u8, then per entry: slot u8, generation u32, enrolled u32, expiry u32, host s, prefix l, user s |
>>>>>>> origin/nonos-gitcred-wire-format
//! | 46 RELEASE | app.terminal* | scheme s, host s, path l | user s, token l |
//!
//! There is no consent op: whether a workbench may use a host's credential
//! is the person's grant, recorded by the kernel, which the keyring asks at
//! each RELEASE. Op 44 is left unused, so no older sender's consent frame
//! is ever read as something else.

use alloc::vec::Vec;

use crate::table::Refusal;

pub const OP_CRED_INDEX: u16 = 40;
pub const OP_CRED_ENROL: u16 = 41;
pub const OP_CRED_LOAD: u16 = 42;
pub const OP_CRED_REMOVE: u16 = 43;
pub const OP_CRED_LIST: u16 = 45;
pub const OP_CRED_RELEASE: u16 = 46;

/// Every credential op.
pub const OPS: [u16; 6] =
    [OP_CRED_INDEX, OP_CRED_ENROL, OP_CRED_LOAD, OP_CRED_REMOVE, OP_CRED_LIST, OP_CRED_RELEASE];

pub const OK: i32 = 0;
pub const E_ACCES: i32 = -13;
pub const E_INVAL: i32 = -22;
pub const E_NOINDEX: i32 = -61;
pub const E_NOENT: i32 = -2;
pub const E_EXPIRED: i32 = -62;
pub const E_CLOCK: i32 = -63;
pub const E_CONSENT: i32 = -64;
pub const E_FULL: i32 = -28;
pub const E_STALE: i32 = -65;
pub const E_EXHAUSTED: i32 = -66;
/// A credential asked for over a scheme other than https.
pub const E_INSECURE: i32 = -68;
/// Sealing or opening failed (no TPM, or a blob for another machine).
pub const E_SEAL: i32 = -67;

/// The status a refusal is answered with.
pub fn status(r: Refusal) -> i32 {
    match r {
        Refusal::NotAllowed => E_ACCES,
        Refusal::Invalid => E_INVAL,
        Refusal::Insecure => E_INSECURE,
        Refusal::NoIndex => E_NOINDEX,
        Refusal::NoEntry => E_NOENT,
        Refusal::Expired => E_EXPIRED,
        Refusal::Clock => E_CLOCK,
        Refusal::NoConsent => E_CONSENT,
        Refusal::Full => E_FULL,
        Refusal::Stale => E_STALE,
        Refusal::Exhausted => E_EXHAUSTED,
    }
}

/// A reader that refuses to run past its input.
pub struct Frame<'a>(pub &'a [u8]);

impl<'a> Frame<'a> {
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.0.len() < n {
            return None;
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Some(head)
    }
    pub fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    pub fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    pub fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    pub fn short(&mut self) -> Option<&'a [u8]> {
        let n = self.u8()? as usize;
        self.take(n)
    }
    pub fn long(&mut self) -> Option<&'a [u8]> {
        let n = u16::from_le_bytes(self.take(2)?.try_into().ok()?) as usize;
        self.take(n)
    }
    /// The value, if nothing follows it.
    pub fn end<T>(self, v: T) -> Option<T> {
        self.0.is_empty().then_some(v)
    }
}

/// The pid every request starts with, and the rest.
pub fn caller(body: &[u8]) -> Option<(u32, Frame<'_>)> {
    let mut f = Frame(body);
    let pid = f.u32()?;
    Some((pid, f))
}

/// INDEX: the blob the shell kept, or None when it has none.
pub fn parse_index(mut f: Frame<'_>) -> Option<Option<&[u8]>> {
    match f.u8()? {
        0 => f.end(None),
        1 => {
            let blob = f.long()?;
            f.end(Some(blob))
        }
        _ => None,
    }
}

/// ENROL's fields.
pub struct Enrol<'a> {
    pub expiry: u32,
    pub host: &'a [u8],
    pub prefix: &'a [u8],
    pub user: &'a [u8],
    pub token: &'a [u8],
}

pub fn parse_enrol(mut f: Frame<'_>) -> Option<Enrol<'_>> {
    let expiry = f.u32()?;
    let host = f.short()?;
    let prefix = f.long()?;
    let user = f.short()?;
    let token = f.long()?;
    f.end(Enrol { expiry, host, prefix, user, token })
}

pub fn parse_load(mut f: Frame<'_>) -> Option<&[u8]> {
    let blob = f.long()?;
    f.end(blob)
}

pub fn parse_remove(mut f: Frame<'_>) -> Option<(u8, u32)> {
    let slot = f.u8()?;
    let generation = f.u32()?;
    f.end((slot, generation))
}

pub fn parse_list(f: Frame<'_>) -> Option<()> {
    f.end(())
}

/// RELEASE's fields: scheme, host and path.
pub fn parse_release(mut f: Frame<'_>) -> Option<(&[u8], &[u8], &[u8])> {
    let scheme = f.short()?;
    let host = f.short()?;
    let path = f.long()?;
    f.end((scheme, host, path))
}

/// Append a u8-length field; refused (None) past 255 bytes.
pub fn put_short(out: &mut Vec<u8>, v: &[u8]) -> Option<()> {
    out.push(u8::try_from(v.len()).ok()?);
    out.extend_from_slice(v);
    Some(())
}

/// Append a u16-length field; refused (None) past 65535 bytes.
pub fn put_long(out: &mut Vec<u8>, v: &[u8]) -> Option<()> {
    out.extend_from_slice(&u16::try_from(v.len()).ok()?.to_le_bytes());
    out.extend_from_slice(v);
    Some(())
}
