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

//! `verify`: the checks of RFC 10049 section 5.4, in the
//! order that believes nothing early. The delegation must verify under the
//! pinned long-term key, and the signed response under the delegated key,
//! before any time in them is read; then the time must lie in the window of
//! the delegation, and the Merkle path must lead from this request to the
//! signed root, so an answer made for another request is refused.

extern crate alloc;

use alloc::vec::Vec;
use nonos_ed25519::{verify as ed_verify, Signature};

use crate::merkle::root;
use crate::message::{u32_value, u64_value, Message};
use crate::request::VERSIONS;
use crate::tag::*;

const DELEGATION: &[u8] = b"Roughtime v1 delegation signature\0";
const RESPONSE: &[u8] = b"Roughtime v1 response signature\0";

/// What a valid answer says: the time it was made, in Unix seconds, and the
/// radius in seconds the server guarantees the true time lies within.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    pub midp: u64,
    pub radi: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Malformed,
    NotResponse,
    OtherNonce,
    Delegation,
    Signature,
    Version,
    Radius,
    Window,
    Path,
}

fn signed(key: &[u8], context: &[u8], value: &[u8], sig: &[u8]) -> bool {
    let (Ok(key), Ok(sig)) = (<&[u8; 32]>::try_from(key), <&[u8; 64]>::try_from(sig)) else {
        return false;
    };
    let mut msg = Vec::with_capacity(context.len() + value.len());
    msg.extend_from_slice(context);
    msg.extend_from_slice(value);
    ed_verify(key, &msg, &Signature::from_bytes(sig))
}

fn part<'a>(m: &Message<'a>, tag: u32) -> Result<&'a [u8], Refusal> {
    m.get(tag).ok_or(Refusal::Malformed)
}

fn nested<'a>(m: &Message<'a>, tag: u32) -> Result<Message<'a>, Refusal> {
    Message::parse(part(m, tag)?).map_err(|_| Refusal::Malformed)
}

/// Check `response`, the message answering `request` (the whole packet it
/// was sent as) and `nonce`, against the pinned key of its server.
pub fn verify(
    response: &[u8],
    request: &[u8],
    nonce: &[u8; 32],
    server: &[u8; 32],
) -> Result<Answer, Refusal> {
    let m = Message::parse(response).map_err(|_| Refusal::Malformed)?;
    if u32_value(part(&m, TYPE)?) != Some(1) {
        return Err(Refusal::NotResponse);
    }
    if part(&m, NONC)? != nonce {
        return Err(Refusal::OtherNonce);
    }
    let cert = nested(&m, CERT)?;
    let dele_bytes = part(&cert, DELE)?;
    if !signed(server, DELEGATION, dele_bytes, part(&cert, SIG)?) {
        return Err(Refusal::Delegation);
    }
    let dele = Message::parse(dele_bytes).map_err(|_| Refusal::Malformed)?;
    let srep_bytes = part(&m, SREP)?;
    if !signed(part(&dele, PUBK)?, RESPONSE, srep_bytes, part(&m, SIG)?) {
        return Err(Refusal::Signature);
    }
    let srep = Message::parse(srep_bytes).map_err(|_| Refusal::Malformed)?;
    let ver = u32_value(part(&srep, VER)?).ok_or(Refusal::Malformed)?;
    if !VERSIONS.contains(&ver) {
        return Err(Refusal::Version);
    }
    let radi = u32_value(part(&srep, RADI)?).ok_or(Refusal::Malformed)?;
    if radi == 0 {
        return Err(Refusal::Radius);
    }
    let field = |m: &Message, t| part(m, t).and_then(|v| u64_value(v).ok_or(Refusal::Malformed));
    let (midp, mint, maxt) = (field(&srep, MIDP)?, field(&dele, MINT)?, field(&dele, MAXT)?);
    if midp < mint || midp > maxt {
        return Err(Refusal::Window);
    }
    let index = u32_value(part(&m, INDX)?).ok_or(Refusal::Malformed)?;
    if root(request, part(&m, PATH)?, index).as_ref().map(|r| &r[..]) != Some(part(&srep, ROOT)?) {
        return Err(Refusal::Path);
    }
    Ok(Answer { midp, radi })
}
