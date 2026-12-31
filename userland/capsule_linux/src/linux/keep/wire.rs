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

//! The kept home's wire, from the run role to the keep role: the sealed
//! bytes of one delta or snapshot of the home, or of the home's own key as
//! the keyring sealed it, fed to the data volume. The
//! keep role names the file itself, from the home it was started for; a
//! request names only its kind and number. A frame is
//!
//! `magic "NKP1" | op u8 | status u8 | 0 u16 | len u32 LE | body[len]`
//!
//! | op | request body | reply |
//! |---|---|---|
//! | `PUT` 1 | `kind u8 | seq u64 | offset u64 | total u64 | sha256[32] | chunk` | `OK` when the chunk is taken; `ON_DISK` when the file is whole and linked |
//! | `DROP` 2 | `kind u8 | seq u64` | `OK` once the file is gone or was never there; `E_SEQ` for the newer snapshot or a delta after it |
//! | `FORGET` 3 | empty | `OK` once the key and every record of the home it can name are gone |
//!
//! The key is put once, as number 0 in one chunk, and never dropped.
//!
//! A put begins at offset 0 and each chunk starts where the last ended.
//! The volume links the file under its name only when every byte came and
//! the SHA-256 is the one named, so a power cut leaves it whole or absent.

use alloc::vec::Vec;

pub const MAGIC: [u8; 4] = *b"NKP1";
pub const HEADER: usize = 12;
pub const MAX_BODY: usize = 64 * 1024;
/// The bytes of a put's request before its chunk.
pub const PUT_HEAD: usize = 1 + 8 + 8 + 8 + 32;

pub const PUT: u8 = 1;
pub const DROP: u8 = 2;
/// The whole home taken away, as the person asked.
pub const FORGET: u8 = 3;

pub const DELTA: u8 = 0;
pub const SNAPSHOT: u8 = 1;
/// The home's key, sealed by the keyring under its master: kept beside the
/// home so that the keyring can give the key back at the next start.
pub const KEY: u8 = 2;
/// The most bytes of a sealed key.
pub const KEY_MAX: u64 = 256;

pub const OK: u8 = 0;
/// The file is whole, verified and linked: a write it holds survives a cut.
pub const ON_DISK: u8 = 1;
pub const E_ACCES: u8 = 2;
pub const E_LEN: u8 = 3;
/// A number not past the last of the home, a snapshot of the slot of the
/// newer one, a key where one is kept, a chunk out of place, or a total
/// that changed.
pub const E_SEQ: u8 = 4;
/// Past the room a kept home has.
pub const E_FULL: u8 = 5;
/// The volume did not take it; nothing of this file is kept.
pub const E_IO: u8 = 6;

/// A put's request, read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Put<'a> {
    pub kind: u8,
    pub seq: u64,
    pub offset: u64,
    pub total: u64,
    pub sha: [u8; 32],
    pub chunk: &'a [u8],
}

fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// The op and body of a request frame with status 0, or None.
pub fn request(frame: &[u8]) -> Option<(u8, &[u8])> {
    let head = frame.get(..HEADER)?;
    let len = u32::from_le_bytes([head[8], head[9], head[10], head[11]]) as usize;
    let body = &frame[HEADER..];
    let fits = head[..4] == MAGIC && head[5] == 0 && head[6..8] == [0, 0];
    (fits && matches!(head[4], PUT | DROP | FORGET) && len <= MAX_BODY && body.len() == len)
        .then_some((head[4], body))
}

pub fn frame(op: u8, status: u8, body: &[u8]) -> Option<Vec<u8>> {
    if body.len() > MAX_BODY {
        return None;
    }
    let mut out = Vec::with_capacity(HEADER + body.len());
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&[op, status, 0, 0]);
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    Some(out)
}

pub fn put_of(b: &[u8]) -> Option<Put<'_>> {
    let kind = *b.first()?;
    let (seq, offset, total) = (u64_at(b, 1)?, u64_at(b, 9)?, u64_at(b, 17)?);
    let sha: [u8; 32] = b.get(25..PUT_HEAD)?.try_into().ok()?;
    let chunk = &b[PUT_HEAD..];
    let end = offset.checked_add(chunk.len() as u64)?;
    (matches!(kind, DELTA | SNAPSHOT | KEY) && end <= total).then_some(Put {
        kind,
        seq,
        offset,
        total,
        sha,
        chunk,
    })
}

pub fn put_body(p: &Put<'_>) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(PUT_HEAD + p.chunk.len());
    out.push(p.kind);
    out.extend_from_slice(&p.seq.to_le_bytes());
    out.extend_from_slice(&p.offset.to_le_bytes());
    out.extend_from_slice(&p.total.to_le_bytes());
    out.extend_from_slice(&p.sha);
    out.extend_from_slice(p.chunk);
    (out.len() <= MAX_BODY).then_some(out)
}

pub fn drop_of(b: &[u8]) -> Option<(u8, u64)> {
    match b {
        [kind @ (DELTA | SNAPSHOT), rest @ ..] if rest.len() == 8 => Some((*kind, u64_at(b, 1)?)),
        _ => None,
    }
}

pub fn drop_body(kind: u8, seq: u64) -> [u8; 9] {
    let mut out = [0u8; 9];
    out[0] = kind;
    out[1..].copy_from_slice(&seq.to_le_bytes());
    out
}

/// The data volume name of one file of the home `id`, lowercase hex within
/// the volume's name rule: `/h-<id>-d<seq>` for a delta, and for a snapshot
/// `/h-<id>-s<slot>`, one of two slots by the parity of its number. The
/// volume lists no names, so a restart finds the home by asking for these:
/// the two slots, then each delta after the newer snapshot in turn. The
/// key is `/h-<id>-k`.
pub fn name(id: &[u8; 8], kind: u8, seq: u64) -> Vec<u8> {
    let hex = |b: u8| b"0123456789abcdef"[usize::from(b)];
    let mut out = Vec::from(&b"/h-"[..]);
    id.iter().for_each(|b| out.extend_from_slice(&[hex(b >> 4), hex(b & 15)]));
    out.push(b'-');
    match kind {
        SNAPSHOT => out.extend_from_slice(&[b's', hex((seq & 1) as u8)]),
        KEY => out.push(b'k'),
        _ => {
            out.push(b'd');
            (0..16).rev().for_each(|i| out.push(hex(((seq >> (i * 4)) & 15) as u8)));
        }
    }
    out
}

/// The id of the kept home of listing `package`: the first 8 bytes of its
/// BLAKE3 under this wire's own label. The run role and the keep role
/// derive it alike, and neither is told it by the other.
pub fn home_id(package: &[u8]) -> [u8; 8] {
    let mut h = blake3::Hasher::new();
    h.update(b"nonos.keep.home.1\0").update(package);
    let mut out = [0u8; 8];
    out.copy_from_slice(&h.finalize().as_bytes()[..8]);
    out
}

/// The home a keep role's arguments name: `keep`, then the listing whose
/// home it is as its run is named (`deb:nonos-simplex-core`), and nothing more.
pub fn home_of(args: &[u8]) -> Option<[u8; 8]> {
    let mut parts = args.split(|b| *b == 0).filter(|p| !p.is_empty());
    let (word, package) = (parts.next()?, parts.next()?);
    let plain = |b: &u8| {
        b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_' | b':')
    };
    let named = (1..=64).contains(&package.len()) && package.iter().all(plain);
    (word == b"keep" && named && parts.next().is_none()).then(|| home_id(package))
}
