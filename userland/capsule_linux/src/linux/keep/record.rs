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

//! A kept home's records: what one delta or snapshot holds, and how it is
//! sealed. A record is `magic "NKR1" | seq u64 | nonce[12] | ciphertext and
//! tag`,
//! ChaCha20-Poly1305 under the listing's home key with a nonce drawn at
//! random for each record. Its number is in the clear, for a restart to find
//! where the home stands without the key; its associated data binds the
//! home, the kind, that number and the hash of the record before it, so a
//! record of another home, a missing one, one out of order, one whose number
//! was changed or one cut short does not open.
//!
//! What a record holds, once opened, is a list of steps on the home's files:
//!
//! | step | body |
//! |---|---|
//! | `WRITE` 1 | `path_len u16 | path | offset u64 | len u32 | bytes` |
//! | `SIZE` 2 | `path_len u16 | path | size u64` |
//! | `REMOVE` 3 | `path_len u16 | path` |
//! | `RENAME` 4 | `path_len u16 | path | to_len u16 | to` |
//!
//! A snapshot holds the whole home and is taken over an empty one; a delta
//! is taken over what the records before it made.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use chacha20poly1305::aead::{AeadInPlace, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce, Tag};

pub const MAGIC: [u8; 4] = *b"NKR1";
const LABEL: &[u8] = b"nonos.keep.record.1\0";
pub const NONCE: usize = 12;
/// The bytes before the ciphertext: magic, number, nonce.
pub const HEAD: usize = 4 + 8 + NONCE;
const TAG: usize = 16;
/// The hash a home's first record names as the one before it.
pub const FIRST: [u8; 32] = [0; 32];
/// The longest path a step names.
pub const PATH_MAX: usize = 4096;

pub const WRITE: u8 = 1;
pub const SIZE: u8 = 2;
pub const REMOVE: u8 = 3;
pub const RENAME: u8 = 4;

/// One step on the home's files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Write { path: Vec<u8>, offset: u64, bytes: Vec<u8> },
    Size { path: Vec<u8>, size: u64 },
    Remove { path: Vec<u8> },
    Rename { path: Vec<u8>, to: Vec<u8> },
}

/// Where a record stands among the home's records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub home: [u8; 8],
    pub kind: u8,
    pub seq: u64,
    /// The hash of the record before it (FIRST for none).
    pub prev: [u8; 32],
}

/// Why a record does not open, or its steps do not apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not a record, or sealed under another key, place or record before.
    Sealed,
    /// Opened, and its steps do not read.
    Steps,
}

/// The number a record says it has, read without the key: the start of a
/// record, at least its magic and number.
pub fn seq_of(head: &[u8]) -> Option<u64> {
    (head.get(..4)? == MAGIC)
        .then(|| Some(u64::from_le_bytes(head.get(4..12)?.try_into().ok()?)))?
}

/// The hash a record is known by, as the next one names it.
pub fn hash(sealed: &[u8]) -> [u8; 32] {
    *blake3::hash(sealed).as_bytes()
}

fn aad(p: &Place) -> Vec<u8> {
    let mut out = Vec::with_capacity(LABEL.len() + 8 + 1 + 8 + 32);
    out.extend_from_slice(LABEL);
    out.extend_from_slice(&p.home);
    out.push(p.kind);
    out.extend_from_slice(&p.seq.to_le_bytes());
    out.extend_from_slice(&p.prev);
    out
}

fn path(out: &mut Vec<u8>, p: &[u8]) {
    out.extend_from_slice(&(p.len() as u16).to_le_bytes());
    out.extend_from_slice(p);
}

/// The steps as a record's plaintext; None for a path past PATH_MAX or a
/// write past what one step holds.
pub fn encode(steps: &[Step]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for s in steps {
        let p = match s {
            Step::Write { path, .. } | Step::Size { path, .. } | Step::Remove { path } => path,
            Step::Rename { path, to } if !to.is_empty() && to.len() <= PATH_MAX => path,
            Step::Rename { .. } => return None,
        };
        if p.is_empty() || p.len() > PATH_MAX {
            return None;
        }
        match s {
            Step::Write { path: p, offset, bytes } => {
                let len = u32::try_from(bytes.len()).ok()?;
                out.push(WRITE);
                path(&mut out, p);
                out.extend_from_slice(&offset.to_le_bytes());
                out.extend_from_slice(&len.to_le_bytes());
                out.extend_from_slice(bytes);
            }
            Step::Size { path: p, size } => {
                out.push(SIZE);
                path(&mut out, p);
                out.extend_from_slice(&size.to_le_bytes());
            }
            Step::Remove { path: p } => {
                out.push(REMOVE);
                path(&mut out, p);
            }
            Step::Rename { path: p, to } => {
                out.push(RENAME);
                path(&mut out, p);
                path(&mut out, to);
            }
        }
    }
    Some(out)
}

fn take<'a>(b: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (head, rest) = (b.get(..n)?, b.get(n..)?);
    *b = rest;
    Some(head)
}

fn word<const N: usize>(b: &mut &[u8]) -> Option<[u8; N]> {
    take(b, N)?.try_into().ok()
}

/// The steps of a record's plaintext, or None where it does not read.
pub fn decode(mut b: &[u8]) -> Option<Vec<Step>> {
    let mut steps = Vec::new();
    while let Some(&op) = b.first() {
        b = &b[1..];
        let n = u16::from_le_bytes(word::<2>(&mut b)?) as usize;
        if n == 0 || n > PATH_MAX {
            return None;
        }
        let path = take(&mut b, n)?.to_vec();
        steps.push(match op {
            WRITE => {
                let offset = u64::from_le_bytes(word::<8>(&mut b)?);
                let len = u32::from_le_bytes(word::<4>(&mut b)?) as usize;
                Step::Write { path, offset, bytes: take(&mut b, len)?.to_vec() }
            }
            SIZE => Step::Size { path, size: u64::from_le_bytes(word::<8>(&mut b)?) },
            REMOVE => Step::Remove { path },
            RENAME => {
                let m = u16::from_le_bytes(word::<2>(&mut b)?) as usize;
                if m == 0 || m > PATH_MAX {
                    return None;
                }
                Step::Rename { path, to: take(&mut b, m)?.to_vec() }
            }
            _ => return None,
        });
    }
    Some(steps)
}

/// Seal `plain` at place `p` under `key` with `nonce`, drawn at random by
/// the caller for this record alone.
pub fn seal(key: &[u8; 32], nonce: &[u8; NONCE], p: &Place, plain: &[u8]) -> Option<Vec<u8>> {
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let mut body = plain.to_vec();
    let tag =
        cipher.encrypt_in_place_detached(Nonce::from_slice(nonce), &aad(p), &mut body).ok()?;
    let mut out = Vec::with_capacity(HEAD + body.len() + TAG);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&p.seq.to_le_bytes());
    out.extend_from_slice(nonce);
    out.extend_from_slice(&body);
    out.extend_from_slice(tag.as_slice());
    Some(out)
}

/// The plaintext of a record sealed at place `p` under `key`.
pub fn open(key: &[u8; 32], p: &Place, sealed: &[u8]) -> Result<Vec<u8>, Refused> {
    let head = HEAD;
    if sealed.len() < head + TAG || seq_of(sealed) != Some(p.seq) {
        return Err(Refused::Sealed);
    }
    let nonce = Nonce::from_slice(&sealed[MAGIC.len() + 8..head]);
    let (body, tag) = sealed[head..].split_at(sealed.len() - head - TAG);
    let mut out = body.to_vec();
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    cipher
        .decrypt_in_place_detached(nonce, &aad(p), &mut out, Tag::from_slice(tag))
        .map_err(|_| Refused::Sealed)?;
    Ok(out)
}

/// The home's files as the records make them, path to bytes.
pub type Files = BTreeMap<Vec<u8>, Vec<u8>>;

/// The steps taken over `files`: a write past a file's end fills the gap
/// with zeros, as a file system does; a size cuts or grows it.
pub fn apply(files: &mut Files, steps: &[Step], most: u64) -> Result<(), Refused> {
    for s in steps {
        match s {
            Step::Write { path, offset, bytes } => {
                let end = offset.checked_add(bytes.len() as u64).ok_or(Refused::Steps)?;
                if end > most {
                    return Err(Refused::Steps);
                }
                let f = files.entry(path.clone()).or_default();
                if (f.len() as u64) < end {
                    f.resize(end as usize, 0);
                }
                f[*offset as usize..end as usize].copy_from_slice(bytes);
            }
            Step::Size { path, size } => {
                if *size > most {
                    return Err(Refused::Steps);
                }
                files.entry(path.clone()).or_default().resize(*size as usize, 0);
            }
            Step::Remove { path } => {
                files.remove(path);
            }
            Step::Rename { path, to } => {
                let moved = files.remove(path).ok_or(Refused::Steps)?;
                files.insert(to.clone(), moved);
            }
        }
    }
    Ok(())
}
