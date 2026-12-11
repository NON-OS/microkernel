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
//! A packetdrill segment line read: its flags (`S`, `.` for ACK, `P`, `F`,
//! `R`), `start:end(len)` relative to the first sequence number of its sender,
//! then `ack N`, `win N` and its options in angle brackets, `<...>` for any.
//! A segment of another protocol, or a field the runner does not read, is
//! said as not applicable.

use std::string::String;
use std::vec::Vec;

use crate::peer::{ACK, FIN, PSH, RST, SYN};

#[derive(Clone, Debug, PartialEq)]
pub enum Opt {
    Mss(u16),
    Nop,
    Wscale(u8),
    SackOk,
    Ts(u32, u32),
    Eol,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pkt {
    pub flags: u8,
    pub start: u32,
    pub len: u32,
    pub ack: Option<u32>,
    pub win: Option<u16>,
    /// The options as written, or None for `<...>` and for none written on
    /// a segment the stack sends (any options pass).
    pub opts: Option<Vec<Opt>>,
}

pub fn read(s: &str) -> Result<Pkt, String> {
    let (head, opts) = match s.find('<') {
        Some(i) => (&s[..i], Some(s[i..].trim())),
        None => (s, None),
    };
    let mut words = head.split_whitespace();
    let flag_word = words.next().ok_or("an empty segment")?;
    let mut flags = 0;
    for c in flag_word.chars() {
        flags |= match c {
            'S' => SYN,
            'F' => FIN,
            'R' => RST,
            'P' => PSH,
            '.' => ACK,
            _ => return Err(format!("a segment the runner does not read: {s}")),
        };
    }
    let range = words.next().ok_or("no sequence range")?;
    let (span, len) = range.split_once('(').ok_or("no length")?;
    let (start, _) = span.split_once(':').ok_or("no sequence range")?;
    let start = start.parse().map_err(|_| format!("a sequence number: {start}"))?;
    let len = len.trim_end_matches(')').parse().map_err(|_| format!("a length: {len}"))?;
    let (mut ack, mut win) = (None, None);
    while let Some(w) = words.next() {
        let v = words.next().ok_or(format!("{w} without a value"))?;
        match w {
            "ack" => ack = Some(v.parse().map_err(|_| format!("an ack: {v}"))?),
            "win" => win = Some(v.parse().map_err(|_| format!("a window: {v}"))?),
            _ => return Err(format!("a field the runner does not read: {w}")),
        }
    }
    let opts = match opts {
        None | Some("<...>") => None,
        Some(o) => Some(options(o.trim_start_matches('<').trim_end_matches('>'))?),
    };
    Ok(Pkt { flags, start, len, ack, win, opts })
}

fn options(list: &str) -> Result<Vec<Opt>, String> {
    let mut out = Vec::new();
    for o in list.split(',').map(str::trim).filter(|o| !o.is_empty()) {
        let w: Vec<&str> = o.split_whitespace().collect();
        let num = |i: usize| w.get(i).and_then(|v| v.parse::<u32>().ok()).ok_or(format!("an option: {o}"));
        out.push(match w[0] {
            "mss" => Opt::Mss(num(1)? as u16),
            "nop" => Opt::Nop,
            "wscale" => Opt::Wscale(num(1)? as u8),
            "sackOK" => Opt::SackOk,
            "TS" => Opt::Ts(num(2)?, num(4)?),
            "eol" => Opt::Eol,
            _ => return Err(format!("an option the runner does not read: {o}")),
        });
    }
    Ok(out)
}

/// The options' wire bytes, as the peer sends them.
pub fn encode(opts: &[Opt]) -> Vec<u8> {
    let mut out = Vec::new();
    for o in opts {
        match *o {
            Opt::Mss(m) => out.extend_from_slice(&[2, 4, (m >> 8) as u8, m as u8]),
            Opt::Nop => out.push(1),
            Opt::Wscale(s) => out.extend_from_slice(&[3, 3, s]),
            Opt::SackOk => out.extend_from_slice(&[4, 2]),
            Opt::Ts(v, e) => {
                out.extend_from_slice(&[8, 10]);
                out.extend_from_slice(&v.to_be_bytes());
                out.extend_from_slice(&e.to_be_bytes());
            }
            Opt::Eol => out.push(0),
        }
    }
    out
}
