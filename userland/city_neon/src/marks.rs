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
//! What the ASCII look names over the city, found as a frame is drawn:
//! each landmark and district by name at the near corner of its block, and
//! each agent where it stands, in the colour of what it is doing. Places
//! are in picture pixels, as the view drew them.

use alloc::string::String;
use alloc::vec::Vec;
use nonos_city::world::layout::{
    block_origin, AGORA_BLOCK, HALL_BLOCK, HARBOUR_BLOCK, KERNEL_BLOCK, PLANT_BLOCK, PLOTS,
};
use nonos_city::City;

use super::crowd::Person;
use super::iso::{View, TILE};

/// A name set over the city: its text and where its middle goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub at: (i64, i64),
    pub text: String,
}

/// An agent: where it stands and the colour of what it is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Agent {
    pub at: (i64, i64),
    pub ink: u32,
}

/// The longest name set, in characters: the path of a district is cut to it.
pub const LONGEST: usize = 14;

const LANDMARKS: [(u32, &str); 5] = [
    (HALL_BLOCK, "HALL"),
    (PLANT_BLOCK, "PLANT"),
    (KERNEL_BLOCK, "KERNEL"),
    (HARBOUR_BLOCK, "HARBOUR"),
    (AGORA_BLOCK, "AGORA"),
];

/// The near corner of block `index`, where its name goes.
fn corner(view: &View, index: u32) -> (i64, i64) {
    let (bx, by) = block_origin(index);
    let (u, v) = ((bx + PLOTS) as i64 * TILE, (by + PLOTS) as i64 * TILE);
    view.at(u, v, 0)
}

/// The name of a district as set: its last path part, upper case, cut short.
fn short(name: &str) -> String {
    let last = name.trim_end_matches('/').rsplit('/').next().unwrap_or(name);
    last.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(LONGEST)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Every landmark and district name, where the view puts it; a name
/// shared by districts is numbered from its second.
pub fn names(city: &City, view: &View) -> Vec<Mark> {
    let mut out: Vec<Mark> = LANDMARKS
        .iter()
        .map(|&(b, n)| Mark { at: corner(view, b), text: String::from(n) })
        .collect();
    let mut seen: Vec<String> = Vec::new();
    for d in &city.districts {
        // A full district opens another block under its name: the second
        // and later are numbered, so each block is told apart.
        let one = short(&d.name);
        let n = seen.iter().filter(|s| **s == one).count();
        seen.push(one.clone());
        let text = if n == 0 { one } else { alloc::format!("{one} {}", n + 1) };
        if !text.is_empty() {
            out.push(Mark { at: corner(view, d.block), text });
        }
    }
    out
}

/// Each agent where the view puts it.
pub fn agents(people: &[Person], view: &View) -> Vec<Agent> {
    people
        .iter()
        .map(|p| Agent { at: view.at(p.at.0, p.at.1, 0), ink: super::avatar::trim(p.doing) })
        .collect()
}
