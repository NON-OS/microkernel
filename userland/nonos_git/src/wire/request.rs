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
//! The body of a `git-upload-pack` request.

extern crate alloc;

use alloc::vec::Vec;

use crate::oid::ObjectId;

use super::pkt::encode_pkt;

/// Ask for `wants` with no history, which is what a depth-one clone sends.
///
/// The first want carries the capabilities. `no-progress` keeps the sideband
/// free of status text, and `ofs-delta` lets the server use the compact delta
/// form, which the pack reader resolves. Nothing else is claimed, so the
/// server sends a plain pack rather than a multiplexed stream.
pub fn want_request(wants: &[ObjectId], depth: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, id) in wants.iter().enumerate() {
        let mut line = Vec::new();
        line.extend_from_slice(b"want ");
        line.extend_from_slice(id.to_hex().as_bytes());
        if i == 0 {
            line.extend_from_slice(b" no-progress ofs-delta");
        }
        line.push(b'\n');
        encode_pkt(&line, &mut out);
    }
    if depth > 0 {
        let mut line = Vec::new();
        line.extend_from_slice(b"deepen ");
        push_decimal(&mut line, depth);
        line.push(b'\n');
        encode_pkt(&line, &mut out);
    }
    // Flush ends the want section, then `done` says there is nothing we have.
    out.extend_from_slice(b"0000");
    encode_pkt(b"done\n", &mut out);
    out
}

fn push_decimal(out: &mut Vec<u8>, mut v: u32) {
    if v == 0 {
        out.push(b'0');
        return;
    }
    let start = out.len();
    while v > 0 {
        out.push(b'0' + (v % 10) as u8);
        v /= 10;
    }
    out[start..].reverse();
}

/// What a fetch asks for, beyond the wants.
pub struct FetchAsk<'a> {
    /// The commits wanted. At least one.
    pub wants: &'a [ObjectId],
    /// Commits this repository has, so the server sends only what is new.
    pub haves: &'a [ObjectId],
    /// The commits this repository's history is cut at (`.git/shallow`).
    /// Sent so the server does not take their parents as present.
    pub shallow: &'a [ObjectId],
    /// `Some(n)` to cut or extend the history at `n` commits from each want;
    /// `Some(DEEPEN_ALL)` to fetch every missing ancestor (an unshallow).
    pub deepen: Option<u32>,
}

/// The depth git itself sends for `--unshallow`: the largest an `int` holds,
/// which the server reads as "the whole history".
pub const DEEPEN_ALL: u32 = 0x7fff_ffff;

/// The most `have` lines one request carries. The tips of a repository's
/// refs are what is sent, and a repository with more refs than this sends
/// its first ones: the server then may send objects that are already here,
/// which costs transfer, never correctness.
pub const MAX_HAVES: usize = 256;

/// Build a one-round fetch request: wants, shallow lines, the depth, a
/// flush, haves, then `done`.
///
/// One round with `done` is what a stateless HTTP fetch may do. It gives up
/// the server's help in finding older common commits, which matters only
/// when no tip sent here is known to the server. `shallow` is claimed only
/// when the request carries shallow or deepen lines, and only when the
/// server advertised it; `None` is returned when the request needs a
/// capability the server did not list, rather than sending one it would
/// reject.
pub fn fetch_request(ask: &FetchAsk<'_>, server_caps: &[alloc::string::String]) -> Option<Vec<u8>> {
    use super::advert::has_cap;
    let needs_shallow = !ask.shallow.is_empty() || ask.deepen.is_some();
    if ask.wants.is_empty() || (needs_shallow && !has_cap(server_caps, "shallow")) {
        return None;
    }
    if matches!(ask.deepen, Some(0)) {
        return None;
    }
    let mut out = Vec::new();
    for (i, id) in ask.wants.iter().enumerate() {
        let mut line = Vec::from(&b"want "[..]);
        line.extend_from_slice(id.to_hex().as_bytes());
        if i == 0 {
            for cap in ["no-progress", "ofs-delta"] {
                if has_cap(server_caps, cap) {
                    line.push(b' ');
                    line.extend_from_slice(cap.as_bytes());
                }
            }
            if needs_shallow {
                line.extend_from_slice(b" shallow");
            }
        }
        line.push(b'\n');
        encode_pkt(&line, &mut out);
    }
    for id in ask.shallow {
        let mut line = Vec::from(&b"shallow "[..]);
        line.extend_from_slice(id.to_hex().as_bytes());
        line.push(b'\n');
        encode_pkt(&line, &mut out);
    }
    if let Some(depth) = ask.deepen {
        let mut line = Vec::from(&b"deepen "[..]);
        push_decimal(&mut line, depth.min(DEEPEN_ALL));
        line.push(b'\n');
        encode_pkt(&line, &mut out);
    }
    out.extend_from_slice(b"0000");
    for id in ask.haves.iter().take(MAX_HAVES) {
        let mut line = Vec::from(&b"have "[..]);
        line.extend_from_slice(id.to_hex().as_bytes());
        line.push(b'\n');
        encode_pkt(&line, &mut out);
    }
    encode_pkt(b"done\n", &mut out);
    Some(out)
}
