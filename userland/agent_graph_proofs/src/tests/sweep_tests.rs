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

//! A seeded sweep: the fixture with bytes changed, lines dropped or lines
//! repeated is read or refused, never more; a refusal names a line the file
//! has; and a file that reads has a box for every task.

use agent_graph::boxed::compile;
use agent_graph::parse;

use crate::fixture::text;

/// xorshift64*: the same cases on every machine.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % below.max(1)
    }
}

fn mutate(r: &mut Seeded, file: &[u8]) -> Vec<u8> {
    let mut lines: Vec<Vec<u8>> = file.split(|b| *b == b'\n').map(<[u8]>::to_vec).collect();
    for _ in 0..1 + r.next(3) {
        let i = r.next(lines.len());
        match r.next(4) {
            0 => {
                lines.remove(i);
            }
            1 => {
                let (copy, at) = (lines[i].clone(), r.next(lines.len()));
                lines.insert(at, copy);
            }
            2 if !lines[i].is_empty() => {
                let at = r.next(lines[i].len());
                lines[i][at] = b" -/.az09#\t,"[r.next(11)];
            }
            _ => {
                let j = r.next(lines.len());
                lines.swap(i, j);
            }
        }
    }
    lines.join(&b'\n')
}

#[test]
fn every_mutant_is_read_or_refused_at_a_line_it_has() {
    let base = text().into_bytes();
    let mut r = Seeded(0x9E37_79B9_7F4A_7C15);
    let (mut read, mut refused) = (0, 0);
    for _ in 0..20_000 {
        let file = mutate(&mut r, &base);
        let lines = file.split(|b| *b == b'\n').count();
        match parse(&file) {
            Ok(g) => {
                read += 1;
                assert!(g.tasks.iter().all(|t| compile(t).is_ok()));
            }
            Err(e) => {
                refused += 1;
                assert!(e.line <= lines, "line {} of {lines}: {}", e.line, e.why);
            }
        }
    }
    assert!(read > 1000 && refused > 1000, "read {read}, refused {refused}");
}
