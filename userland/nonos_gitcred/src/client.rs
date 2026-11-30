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

//! The terminal's side of RELEASE, and the one header the token leaves in.
//!
//! A RELEASE request is the keyring's frame (`seq u32, op u16, 0 u16`)
//! followed by the body wire.rs gives. The reply is `seq u32, status i32`
//! and, on success, `user s, token l`; the user and token are held to the
//! same rules the keyring enrolled them under before anything is built
//! from them, so a reply cannot put a CR, LF or `:` into a header.
//!
//! Every buffer that holds the token is wiped when it is let go: the
//! released pair on drop, the `user:token` joined for encoding, and the
//! header and the request carrying it, which are `Secret`s.

use alloc::vec::Vec;

use crate::field::{self, TOKEN_MAX, USER_MAX};
use crate::wipe::wipe;
use crate::wire::{put_long, put_short, Frame, E_INVAL, OP_CRED_RELEASE};

/// The keyring's request and reply header.
pub const HDR_LEN: usize = 8;

/// The longest reply a RELEASE can have: the header, then a user and a
/// token at their bounds with their lengths.
pub const RELEASE_REPLY_MAX: usize = HDR_LEN + 1 + USER_MAX + 2 + TOKEN_MAX;

/// Bytes that are wiped when dropped. No Debug, so it cannot be printed.
pub struct Secret(Vec<u8>);

impl Secret {
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}

/// A user and token the keyring released, both checked. Wiped on drop.
pub struct Released {
    user: Secret,
    token: Secret,
}

impl Released {
    pub fn user(&self) -> &[u8] {
        self.user.bytes()
    }
}

/// The RELEASE request for `scheme://host` + `path`, from `pid`, or None
/// when a field is too long for its length prefix.
pub fn release_request(
    seq: u32,
    pid: u32,
    scheme: &[u8],
    host: &[u8],
    path: &[u8],
) -> Option<Vec<u8>> {
    let mut out =
        Vec::with_capacity(HDR_LEN + 4 + 1 + scheme.len() + 1 + host.len() + 2 + path.len());
    out.extend_from_slice(&seq.to_le_bytes());
    out.extend_from_slice(&OP_CRED_RELEASE.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&pid.to_le_bytes());
    put_short(&mut out, scheme)?;
    put_short(&mut out, host)?;
    put_long(&mut out, path)?;
    Some(out)
}

/// What the keyring answered to request `seq`: the credential, or the
/// status it refused with. A reply for another request, cut short, with
/// bytes past its last field, or with a user or token that breaks its
/// rule, is E_INVAL. The reply itself is the caller's to wipe.
pub fn released(reply: &[u8], seq: u32) -> Result<Released, i32> {
    let mut f = Frame(reply);
    let got = f.u32().ok_or(E_INVAL)?;
    let status = f.u32().ok_or(E_INVAL)? as i32;
    if got != seq {
        return Err(E_INVAL);
    }
    if status != 0 {
        // A refusal carries no body; a status of 0 is never a refusal.
        return Err(status);
    }
    let user = f.short().ok_or(E_INVAL)?;
    let token = f.long().ok_or(E_INVAL)?;
    if !f.0.is_empty() || field::user(user).is_err() || field::token(token).is_err() {
        return Err(E_INVAL);
    }
    Ok(Released { user: Secret(user.to_vec()), token: Secret(token.to_vec()) })
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(input: &[u8], out: &mut Vec<u8>) {
    for chunk in input.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(B64[(n >> 18) as usize & 63]);
        out.push(B64[(n >> 12) as usize & 63]);
        out.push(if chunk.len() > 1 { B64[(n >> 6) as usize & 63] } else { b'=' });
        out.push(if chunk.len() > 2 { B64[n as usize & 63] } else { b'=' });
    }
}

/// `Authorization: Basic base64(user:token)` and its CRLF, as RFC 7617
/// spells it and git sends it.
pub fn basic(released: &Released) -> Secret {
    let user = released.user.bytes();
    let token = released.token.bytes();
    let mut joined = Secret(Vec::with_capacity(user.len() + 1 + token.len()));
    joined.0.extend_from_slice(user);
    joined.0.push(b':');
    joined.0.extend_from_slice(token);
    let mut line = Vec::with_capacity(23 + joined.0.len().div_ceil(3) * 4);
    line.extend_from_slice(b"Authorization: Basic ");
    base64(&joined.0, &mut line);
    line.extend_from_slice(b"\r\n");
    Secret(line)
}

/// `request` with `header` placed after its request line, or None when
/// `request` has no request line or already carries an Authorization
/// header (any case), so a token is never sent twice or beside another.
pub fn authorized(request: &[u8], header: &Secret) -> Option<Secret> {
    let line_end = request.windows(2).position(|w| w == b"\r\n")? + 2;
    let head_end =
        request.windows(4).position(|w| w == b"\r\n\r\n").map_or(request.len(), |p| p + 2);
    let named = request[..head_end]
        .split(|&b| b == b'\n')
        .any(|l| l.len() >= 14 && l[..14].eq_ignore_ascii_case(b"authorization:"));
    if named {
        return None;
    }
    let mut out = Vec::with_capacity(request.len() + header.0.len());
    out.extend_from_slice(&request[..line_end]);
    out.extend_from_slice(&header.0);
    out.extend_from_slice(&request[line_end..]);
    Some(Secret(out))
}
