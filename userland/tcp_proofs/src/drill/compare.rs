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
//! A segment the stack sent held to the one the script expects. Its flags,
//! sequence number, length and acknowledgement are the rules of TCP and must
//! match; its window and options are the choices of the stack, and a script
//! written against Linux writes those of Linux, so a difference there is named
//! beside the verdict rather than failing it.

use std::string::String;
use std::vec::Vec;

use super::pkt::{Opt, Pkt};
use crate::peer::Seg;

/// How a sent segment met the expected one.
#[derive(Clone, Debug, PartialEq)]
pub enum Met {
    Exact,
    /// The fields of TCP matched; these window or option choices differ.
    Core(Vec<String>),
}

/// The options in `bytes`, as written in a script.
pub fn decode(bytes: &[u8]) -> Vec<Opt> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let len = bytes.get(i + 1).copied().unwrap_or(1).max(2) as usize;
        let field = |k: usize| u32::from_be_bytes(bytes.get(i + k..i + k + 4).and_then(|b| b.try_into().ok()).unwrap_or([0; 4]));
        match bytes[i] {
            0 => {
                // The end of the list; what pads it out is not an option.
                break;
            }
            1 => {
                out.push(Opt::Nop);
                i += 1;
                continue;
            }
            2 => out.push(Opt::Mss(u16::from_be_bytes([bytes.get(i + 2).copied().unwrap_or(0), bytes.get(i + 3).copied().unwrap_or(0)]))),
            3 => out.push(Opt::Wscale(bytes.get(i + 2).copied().unwrap_or(0))),
            4 => out.push(Opt::SackOk),
            8 => out.push(Opt::Ts(field(2), field(6))),
            _ => {}
        }
        i += len;
    }
    out
}

/// `got` held to `want`, sequence numbers made relative by `local` (the
/// stack first) and `remote` (the peer first). Err names what broke
/// The rules of TCP.
pub fn compare(want: &Pkt, got: &Seg, local: u32, remote: u32) -> Result<Met, String> {
    let seq = got.seq.wrapping_sub(local);
    if got.flags != want.flags || seq != want.start || got.payload.len() as u32 != want.len {
        return Err(format!(
            "sent flags {:#04x} seq {seq} len {}, expected flags {:#04x} seq {} len {}",
            got.flags,
            got.payload.len(),
            want.flags,
            want.start,
            want.len
        ));
    }
    if let Some(a) = want.ack {
        let ack = got.ack.wrapping_sub(remote);
        if ack != a {
            return Err(format!("sent ack {ack}, expected ack {a}"));
        }
    }
    let mut diffs = Vec::new();
    if let Some(w) = want.win.filter(|&w| w != got.window) {
        diffs.push(format!("window {} where the script has {w}", got.window));
    }
    if let Some(o) = want.opts.as_ref().filter(|o| **o != decode(&got.options)) {
        diffs.push(format!("options {:?} where the script has {o:?}", decode(&got.options)));
    }
    Ok(if diffs.is_empty() { Met::Exact } else { Met::Core(diffs) })
}
