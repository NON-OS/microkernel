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

//! Host stand-in for the terminal's command/flags, as cat calls it.

// Replaces command/flags, whose builder and accessors for valued and word
// flags cat and rm never call. Their tables are single-letter flags alone:
// this takes the leading words of those letters, `-n` or `-rf`, and passes
// every other word as an operand, as the real parser does for such a table.
use alloc::vec::Vec;

pub struct Spec {
    bools: Vec<u8>,
}

impl Spec {
    pub fn new(_name: &[u8], bools: &[u8]) -> Self {
        Spec { bools: bools.to_vec() }
    }
}

pub struct Parsed<'a> {
    pub operands: Vec<&'a [u8]>,
    set: Vec<u8>,
}

impl Parsed<'_> {
    pub fn has(&self, flag: u8) -> bool {
        self.set.contains(&flag)
    }
}

pub fn parse<'a>(spec: &Spec, args: &[&'a [u8]]) -> Result<Parsed<'a>, Vec<u8>> {
    let mut set = Vec::new();
    let mut at = 0;
    while let Some(word) = args.get(at) {
        let Some(letters) = word.strip_prefix(b"-").filter(|l| !l.is_empty()) else { break };
        if !letters.iter().all(|c| spec.bools.contains(c)) {
            break;
        }
        set.extend_from_slice(letters);
        at += 1;
    }
    Ok(Parsed { operands: args[at..].to_vec(), set })
}
