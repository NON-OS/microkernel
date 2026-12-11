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

//! Every exchange with a model, kept in the run `talk/` folder as plain
//! text: what was asked and what was answered, in the order they happened.

use std::fs;
use std::path::Path;

use crate::engine::Message;

/// Writes exchange number `seq` of `who`, with the receipt of the engine for the
/// answer when it gave one, and returns the next number.
pub fn keep(
    dir: &Path,
    seq: u32,
    who: &str,
    asked: &[Message],
    answer: &str,
    receipt: Option<[u8; 32]>,
) -> std::io::Result<u32> {
    let talk = dir.join("talk");
    fs::create_dir_all(&talk)?;
    let mut text = String::new();
    for m in asked {
        text.push_str(&format!("=== {}\n{}\n", m.speaker.word(), m.text));
    }
    text.push_str(&format!("=== answer\n{answer}\n"));
    if let Some(r) = receipt {
        let hex: String = r.iter().map(|b| format!("{b:02x}")).collect();
        text.push_str(&format!("=== engine receipt\n{hex}\n"));
    }
    fs::write(talk.join(format!("{seq:04}-{who}.txt")), text)?;
    Ok(seq + 1)
}

/// The number after the last exchange `dir` keeps, or 0.
pub fn next_talk(dir: &Path) -> u32 {
    let numbers = fs::read_dir(dir.join("talk")).into_iter().flatten().flatten();
    let seq = |n: String| n.split('-').next().and_then(|s| s.parse::<u32>().ok());
    numbers
        .filter_map(|e| seq(e.file_name().to_string_lossy().into_owned()))
        .map(|s| s + 1)
        .max()
        .unwrap_or(0)
}
