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
//! text: what was asked and what was answered, in the order they happened,
//! with the receipt of the engine and the model that answered, last, so
//! the larger coder a stuck task is moved to can be told from the coder.

use std::fs;
use std::path::Path;

use crate::engine::{Ask, Message};

/// Writes exchange number `seq` of `who`, asked `ask`, with the receipt of
/// the engine for the answer when it gave one and the model `ask` names,
/// and returns the next number.
pub fn keep(
    dir: &Path,
    seq: u32,
    who: &str,
    ask: &Ask,
    answer: &str,
    receipt: Option<[u8; 32]>,
) -> std::io::Result<u32> {
    let talk = dir.join("talk");
    fs::create_dir_all(&talk)?;
    let mut text = format!("{}{answer}\n", question(ask.messages));
    if let Some(r) = receipt {
        let hex: String = r.iter().map(|b| format!("{b:02x}")).collect();
        text.push_str(&format!("=== engine receipt\n{hex}\n"));
    }
    text.push_str(&format!("{MODEL}{}\n", ask.model));
    fs::write(talk.join(format!("{seq:04}-{who}.txt")), text)?;
    Ok(seq + 1)
}

/// The line that opens the name of the model that answered, the last part
/// of a kept exchange.
pub const MODEL: &str = "=== model\n";

/// The number after the last exchange `dir` keeps, or 0.
/// A question as its file opens: each message, then the line that opens
/// the answer.
pub fn question(asked: &[Message]) -> String {
    let said = |m: &Message| format!("=== {}\n{}\n", m.speaker.word(), m.text);
    asked.iter().map(said).collect::<String>() + "=== answer\n"
}

pub fn next_talk(dir: &Path) -> u32 {
    let numbers = fs::read_dir(dir.join("talk")).into_iter().flatten().flatten();
    let seq = |n: String| n.split('-').next().and_then(|s| s.parse::<u32>().ok());
    numbers
        .filter_map(|e| seq(e.file_name().to_string_lossy().into_owned()))
        .map(|s| s + 1)
        .max()
        .unwrap_or(0)
}
