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

//! What a run of the two machines records: each message as the model reads
//! it, what the machine answered, and which commitment each opening opens.

use std::collections::HashMap;
use std::fmt::Write;

use nonos_hash::sha512;
use nsh_crypto::{CT_LEN, EK_LEN};
use tide_mesh::{Code, MeshError, Step};

pub fn bytes<const N: usize>(seed: u64, tag: u8) -> [u8; N] {
    let block = |k: usize| sha512(&[&seed.to_le_bytes()[..], &[tag, k as u8]].concat());
    core::array::from_fn(|i| block(i / 64)[i % 64])
}

pub fn digits(code: &Code) -> String {
    code.shown().chars().filter(char::is_ascii_digit).collect()
}

pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

#[derive(Default)]
pub struct Trace {
    ids: HashMap<Vec<u8>, usize>,
    made: HashMap<(char, u8, u8), (u8, Vec<u8>)>,
    heard: String,
    pub input: String,
    pub output: String,
}

impl Trace {
    fn id(&mut self, body: &[u8]) -> usize {
        let n = self.ids.len();
        *self.ids.entry(body.to_vec()).or_insert(n)
    }

    /// The message as the model reads it: a kind, and for a commit or an
    /// opening its round and which 32 bytes it carries.
    pub fn heard(&mut self, side: char, msg: &[u8]) {
        let line = match (msg.first(), msg.get(1), msg.len().saturating_sub(2)) {
            (Some(1), Some(0), EK_LEN) => "h".to_string(),
            (Some(2), Some(0), CT_LEN) => "r".to_string(),
            (Some(k @ (3 | 4)), Some(r), 32) => {
                format!("{} {r} {}", if *k == 3 { 'c' } else { 'o' }, self.id(&msg[2..]))
            }
            _ => "x".to_string(),
        };
        let _ = writeln!(self.heard, "{side} {line}");
    }

    pub fn answered(&mut self, side: char, code: &Code, said: &Result<Step, MeshError>) {
        let line = match said {
            Err(MeshError::Order) => "e o".to_string(),
            Err(MeshError::Code) => "e c".to_string(),
            Err(e) => format!("e {e:?}"),
            Ok(Step { say, pair }) => {
                let say = match say.as_deref() {
                    Some([k, r, body @ ..]) => {
                        let digit = digits(code).as_bytes().get(usize::from(*r)).copied();
                        if let (3 | 4, Some(d)) = (k, digit) {
                            self.made.insert((side, *k, *r), (d - b'0', body.to_vec()));
                        }
                        format!("{k} {r}")
                    }
                    _ => "-".to_string(),
                };
                format!("k {say}{}", if pair.is_some() { " p" } else { "" })
            }
        };
        let _ = writeln!(self.output, "{line}");
    }

    /// Ends an attempt: its two codes, every commitment with the opening
    /// its maker sent for it, then what the machines heard.
    pub fn close(&mut self, shows: &str, types: &str) {
        let _ = writeln!(self.input, "a {shows} {types}");
        let mut made: Vec<_> = self.made.drain().collect();
        made.sort();
        for ((side, kind, r), (d, commit)) in &made {
            let Some((_, nonce)) = made.iter().find(|m| m.0 == (*side, 4, *r)).map(|m| &m.1) else {
                continue;
            };
            if *kind == 3 {
                let (n, c) = (self.id(nonce), self.id(commit));
                let _ = writeln!(self.input, "f {side} {r} {d} {n} {c}");
            }
        }
        self.input.push_str(&core::mem::take(&mut self.heard));
    }
}
