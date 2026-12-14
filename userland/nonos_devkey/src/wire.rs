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
//! The two developer key ops. A request is the keyring header (seq u32,
//! op u16, a zero u16), the caller pid (u32), then the body; a reply is
//! seq u32, status i32, then on status 0 the body. Integers are little
//! endian. A frame short of its fields or with a byte past them is
//! refused.
//!
//! | op | request body | reply body |
//! |---|---|---|
//! | 60 DEV_KEY | app name length u32, app name | public key of that app, 32 bytes |
//! | 61 DEV_PUBLISH | proposal length u32, proposal | status EINPROGRESS: ticket u64 |
//! | 62 DEV_PUBLISH_DONE | ticket u64 | EINPROGRESS: ticket; 0: index length u32, sealed index |
//! | 63 DEV_PUBLISH_WITHDRAW | ticket u64 | none |
//! | 64 DEV_QUOTE | app name length u32, app name, caps u64, receipt length u32, receipt, trailer length u32, trailer | BLAKE3 of the receipt quoted at publish, 32 bytes |
//! | 65 DEV_QUOTED | none | receipt length u32, the quoted receipt |
//!
//! DEV_QUOTE (ADR 0003) has the kernel quote the receipt of a build with
//! the publish key of this app and keeps it; DEV_QUOTED hands it out once,
//! after the person approved a publish that names its hash as anchor 3.
//!
//! The keyring asks the person on the kernel strip when a publish comes,
//! and seals only once that ask is approved; the caller polls DONE, and
//! takes the ask back with WITHDRAW when it stops waiting. Each app has a
//! key of its own, so listings of two apps do not share one.
//!
//! The serial of the index is the keyring own, never the caller.

pub const OP_DEV_KEY: u16 = 60;
pub const OP_DEV_PUBLISH: u16 = 61;
pub const OP_DEV_PUBLISH_DONE: u16 = 62;
pub const OP_DEV_PUBLISH_WITHDRAW: u16 = 63;
pub const OP_DEV_QUOTE: u16 = 64;
pub const OP_DEV_QUOTED: u16 = 65;
pub const OPS: [u16; 6] = [
    OP_DEV_KEY,
    OP_DEV_PUBLISH,
    OP_DEV_PUBLISH_DONE,
    OP_DEV_PUBLISH_WITHDRAW,
    OP_DEV_QUOTE,
    OP_DEV_QUOTED,
];
/// The longest app name a key is asked for: the kernel strip limit.
pub const APP_MAX: usize = 32;

/// The app name rule of the kernel strip (MAX_APP and app_named in the
/// kernel workbench publish ask): 1 to 32 bytes of printable ASCII with no
/// quote and no backslash, so the name shows verbatim between its quotes.
pub fn app_named(name: &[u8]) -> bool {
    (1..=APP_MAX).contains(&name.len())
        && name.iter().all(|b| (b' '..=b'~').contains(b) && *b != b'"' && *b != b'\\')
}
/// The status of a reply whose ask still waits on the person.
pub const EINPROGRESS: i32 = -115;

pub const HDR_LEN: usize = 8;

pub(crate) fn pid_and_rest(payload: &[u8]) -> Option<(u32, &[u8])> {
    let pid = payload.get(..4)?;
    Some((u32::from_le_bytes([pid[0], pid[1], pid[2], pid[3]]), &payload[4..]))
}

/// The pid and the length-prefixed bytes after it, which fill the rest.
fn pid_and_sized(payload: &[u8]) -> Option<(u32, &[u8])> {
    let (pid, rest) = pid_and_rest(payload)?;
    let (len, rest) = pid_and_rest(rest)?;
    (rest.len() == len as usize).then_some((pid, rest))
}

/// The pid and the app name of a DEV_KEY request, a name the strip shows.
pub fn parse_key(payload: &[u8]) -> Option<(u32, &[u8])> {
    pid_and_sized(payload).filter(|(_, app)| app_named(app))
}

/// The pid and the proposal of a DEV_PUBLISH request.
pub fn parse_publish(payload: &[u8]) -> Option<(u32, &[u8])> {
    pid_and_sized(payload)
}

/// The pid and the ticket of a DEV_PUBLISH_DONE or DEV_PUBLISH_WITHDRAW
/// request.
pub fn parse_done(payload: &[u8]) -> Option<(u32, u64)> {
    let (pid, rest) = pid_and_rest(payload)?;
    let ticket: [u8; 8] = rest.try_into().ok()?;
    Some((pid, u64::from_le_bytes(ticket)))
}

/// The sealed reply body for `index`, or None past a u32 length.
pub fn put_index(index: &[u8]) -> Option<alloc::vec::Vec<u8>> {
    let len = u32::try_from(index.len()).ok()?;
    let mut out = alloc::vec::Vec::with_capacity(4 + index.len());
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(index);
    Some(out)
}
