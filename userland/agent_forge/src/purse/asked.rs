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

//! The payments an answer asks for: each line `SPEND <amount> <recipient>`,
//! the amount in the smallest unit of NOX, the recipient a 40-digit hex address.
//! A line that is not exactly that asks for nothing.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    pub amount: u128,
    pub recipient: [u8; 20],
}

pub fn asked(answer: &str) -> Vec<Asked> {
    answer.lines().filter_map(|l| line(l.trim())).collect()
}

fn line(l: &str) -> Option<Asked> {
    let mut words = l.split_whitespace();
    if words.next()? != "SPEND" {
        return None;
    }
    let amount = words.next()?.parse().ok()?;
    let hex = words.next()?.trim_start_matches("0x");
    if hex.len() != 40 || words.next().is_some() {
        return None;
    }
    let mut recipient = [0u8; 20];
    for (i, pair) in hex.as_bytes().chunks(2).enumerate() {
        recipient[i] = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(Asked { amount, recipient })
}
