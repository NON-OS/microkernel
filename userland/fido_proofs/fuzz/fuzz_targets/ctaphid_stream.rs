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

//! Any bytes as the reports a key sends on one channel, each led by its
//! length. The assembler never panics, and it hears exactly what a plain
//! model of CTAPHID framing hears from the same reports: a message whole
//! and in order, of the length its opening names and never past
//! MESSAGE_MAX; a keepalive of status 1 or 2; an error with its code; and
//! a broken message wherever a report comes out of sequence. An error
//! ends the stream, as it ends a job of the driver.

#![no_main]

use fido_proofs::ctaphid::{Assembler, Heard, MESSAGE_MAX, PACKET};
use libfuzzer_sys::fuzz_target;

const CID: [u8; 4] = [1, 2, 3, 4];

/// The message under way: its command, length, bytes and next sequence.
struct Model(Option<(u8, usize, Vec<u8>, u8)>);

impl Model {
    fn feed(&mut self, p: &[u8]) -> Heard {
        if p.len() < 7 || p[..4] != CID {
            return Heard::Nothing;
        }
        let (cmd, n) = (p[4], usize::from(u16::from_be_bytes([p[5], p[6]])));
        let (data, open) = if cmd & 0x80 != 0 { (&p[7..], true) } else { (&p[5..], false) };
        match (open, cmd, self.0.take()) {
            (true, 0xBB, m) => {
                self.0 = m;
                match (n, p.get(7)) {
                    (1, Some(&s @ (1 | 2))) => Heard::Keepalive(s),
                    _ => Heard::Nothing,
                }
            }
            (true, 0xBF, _) if n == 1 && p.len() > 7 => Heard::Error(p[7]),
            (true, 0xBF, _) | (true, _, Some(_)) => Heard::Broken,
            (true, _, None) if n > MESSAGE_MAX => Heard::Broken,
            (true, _, None) => self.take((cmd, n, Vec::new(), 0), data),
            (false, seq, Some(m)) if seq == m.3 => self.take((m.0, m.1, m.2, seq + 1), data),
            (false, ..) => Heard::Broken,
        }
    }

    fn take(&mut self, (cmd, n, mut got, seq): (u8, usize, Vec<u8>, u8), data: &[u8]) -> Heard {
        got.extend(data.iter().take(n - got.len()));
        if got.len() == n {
            return Heard::Message(cmd, got);
        }
        self.0 = Some((cmd, n, got, seq));
        Heard::Nothing
    }
}

fuzz_target!(|data: &[u8]| {
    let (mut asm, mut model) = (Assembler::new(CID), Model(None));
    let mut rest = data;
    while let Some((&len, tail)) = rest.split_first() {
        let (p, next) = tail.split_at(usize::from(len).min(PACKET).min(tail.len()));
        rest = next;
        let heard = asm.feed(p);
        if let Heard::Message(_, m) = &heard {
            assert!(m.len() <= MESSAGE_MAX);
        }
        assert_eq!(heard, model.feed(p));
        if let Heard::Error(_) = heard {
            break;
        }
    }
});
