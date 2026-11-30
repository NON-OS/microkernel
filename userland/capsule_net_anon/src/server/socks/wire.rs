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

//! The SOCKS5 greeting (RFC 1928 section 3), as bytes.

pub const VERSION: u8 = 5;
const METHOD_NO_AUTH: u8 = 0;
/// Username and password (RFC 1929): the caller's tag for its stream, chosen
/// whenever offered (auth.rs).
pub const METHOD_USER_PASS: u8 = 2;
const METHOD_NONE_ACCEPTABLE: u8 = 0xFF;

/// A method from the private range (X'80' to X'FE') nonos_route_link lists
/// beside no-authentication for an install's download, never chosen in
/// reply: it only marks the stream as an install's, so it may take the warm
/// circuit (manager/warm_rule.rs). net.socks5 reads past it.
pub const METHOD_INSTALL: u8 = 0x80;

/// What a greeting offered, and the bytes it took (`used`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Greeting {
    pub no_auth: bool,
    pub user_pass: bool,
    pub install: bool,
    pub used: usize,
}

impl Greeting {
    /// Username and password when offered, so a tag is kept; else none at all.
    pub fn method(&self) -> Option<u8> {
        if self.user_pass {
            Some(METHOD_USER_PASS)
        } else if self.no_auth {
            Some(METHOD_NO_AUTH)
        } else {
            None
        }
    }
}

/// A whole greeting at the front of `buf`, or `None` while it is incomplete.
/// The methods are as many as the count byte says, at most 255, and none is
/// read past what has arrived.
pub fn greeting(buf: &[u8]) -> Option<Result<Greeting, ()>> {
    let (&ver, rest) = buf.split_first()?;
    if ver != VERSION {
        return Some(Err(()));
    }
    let (&n, methods) = rest.split_first()?;
    let methods = methods.get(..n as usize)?;
    Some(Ok(Greeting {
        no_auth: methods.contains(&METHOD_NO_AUTH),
        user_pass: methods.contains(&METHOD_USER_PASS),
        install: methods.contains(&METHOD_INSTALL),
        used: 2 + n as usize,
    }))
}

/// The answer to a greeting.
pub fn method_reply(method: Option<u8>) -> [u8; 2] {
    [VERSION, method.unwrap_or(METHOD_NONE_ACCEPTABLE)]
}
