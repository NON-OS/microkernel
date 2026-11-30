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

//! RFC 1929 username and password, as bytes. No crate paths, so the host
//! proofs mount this file as it is.

extern crate alloc;

use alloc::vec::Vec;

/// RFC 1929's subnegotiation version, and the answer that accepts.
const AUTH_VERSION: u8 = 1;
pub const AUTH_OK: [u8; 2] = [AUTH_VERSION, 0];

/// A whole username and password request at the front of `buf`: the tag it
/// gives, the username and password each behind its length so no two pairs
/// give the same tag, and how many bytes it took. `None` while incomplete.
pub fn user_pass(buf: &[u8]) -> Option<Result<(Vec<u8>, usize), ()>> {
    let (&ver, rest) = buf.split_first()?;
    if ver != AUTH_VERSION {
        return Some(Err(()));
    }
    let (&ulen, rest) = rest.split_first()?;
    let user = rest.get(..ulen as usize)?;
    let (&plen, rest) = rest.get(ulen as usize..)?.split_first()?;
    let pass = rest.get(..plen as usize)?;
    let mut tag = Vec::with_capacity(2 + user.len() + pass.len());
    tag.push(ulen);
    tag.extend_from_slice(user);
    tag.push(plen);
    tag.extend_from_slice(pass);
    Some(Ok((tag, 3 + ulen as usize + plen as usize)))
}
