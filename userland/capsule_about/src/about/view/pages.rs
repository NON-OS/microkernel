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

//! The pages: one a step, one a program.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use super::page::{Block, Page};
use crate::about::data::caps::ALL_CAPS;
use crate::about::data::proofs::judge::facts::Keys;
use crate::about::data::proofs::judge::guide::{guide, program_elsewhere, title};
use crate::about::data::proofs::judge::programs::Row;
use crate::about::data::proofs::judge::state::State;
use crate::about::data::proofs::judge::step::{Step, CHAIN};
use crate::about::data::proofs::judge::text::hex;

/// Why no step of the boot chain has a time beside it.
const NO_TIME: &str =
    "In this boot, before the first program ran. The kernel keeps no time for it.";

pub fn step_page(s: &Step, keys: Keys) -> Page {
    let g = guide(s.item, keys);
    let mut blocks =
        vec![Block::Text("Checked", g.checked.into()), Block::Text("Against", g.against.into())];
    blocks.extend(s.values.iter().map(|v| Block::Value(v.label, v.text.clone())));
    if CHAIN[..CHAIN.len() - 1].contains(&s.item) {
        blocks.push(Block::Text("When", NO_TIME.into()));
    }
    blocks.push(Block::Text("Not covered", g.limits.into()));
    blocks.push(Block::Text("On another machine", g.elsewhere.into()));
    blocks.extend(g.command.map(|c| Block::Command(c.into())));
    Page {
        title: title(s.item).into(),
        state: s.state,
        word: s.word,
        reason: s.reason.clone(),
        blocks,
    }
}

pub fn program_page(r: &Row, keys: Keys) -> Page {
    let mut blocks = Vec::new();
    if let Some(m) = &r.measurement {
        blocks.push(Block::Value("Measurement (BLAKE3)", hex(m)));
    }
    if r.pid != 0 {
        capabilities(r, &mut blocks);
        blocks.push(Block::Value("Process", r.pid.to_string()));
    }
    if let Some(t) = &r.started {
        blocks.push(Block::Text("Started", t.clone()));
    }
    if let (State::Proven, Some(caps)) = (r.state, r.admitted) {
        blocks.push(Block::Text("On another machine", program_elsewhere(keys).into()));
        blocks.push(Block::Command(format!(
            "nonos-proof-verify capsule --root ROOT --image PROGRAM --caps {caps:x} TRAILER"
        )));
    }
    Page { title: r.name.clone(), state: r.state, word: r.word, reason: r.reason.into(), blocks }
}

/// What it holds now, and what it was admitted with when that differs.
fn capabilities(r: &Row, blocks: &mut Vec<Block>) {
    if let Some(now) = r.caps {
        blocks.push(Block::Text("May do now", names(now)));
        blocks.push(Block::Value("Capability word", format!("{now:#x}")));
    }
    if let Some(then) = r.admitted.filter(|a| Some(*a) != r.caps) {
        blocks.push(Block::Text("At admission", names(then)));
        blocks.push(Block::Value("Word at admission", format!("{then:#x}")));
    }
}

/// The capabilities by name, and how many bits have none this window knows.
fn names(caps: u64) -> String {
    let known: Vec<&str> = ALL_CAPS
        .iter()
        .filter(|c| caps & c.bit != 0)
        .filter_map(|c| core::str::from_utf8(c.name).ok())
        .collect();
    let named = ALL_CAPS.iter().fold(0, |m, c| m | c.bit);
    let more = (caps & !named).count_ones();
    match (known.is_empty(), more) {
        (true, 0) => String::from("Nothing by itself."),
        (_, 0) => known.join(", "),
        (true, n) => format!("{n} not named here"),
        (false, n) => format!("{}, and {n} not named here", known.join(", ")),
    }
}
