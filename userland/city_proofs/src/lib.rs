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
//! What the proofs and the benchmark share: replaying a log into a city,
//! drawing it into a fresh frame, and the hash of a frame.

extern crate alloc;

/// The City looks and the grade over them, as the City lays them out.
#[path = "../../capsule_city/src/city"]
pub mod city {
    pub mod grade;
    pub mod looks;
    mod looks_neon;
    pub mod save_steps;
}

use nonos_city::{render, City, Frame};
use nonos_eventlog::{LogError, LogReader};

/// The 16-agent fixture: the tree of capsule_terminal dealt to 16 builders by
/// `city_feed tree userland/capsule_terminal <log> 16`, a load fixture of
/// real files, not a record of who wrote them.
pub const TERMINAL16: &[u8] = include_bytes!("../vectors/terminal16.nevl");

/// The city after every record of `log`, or the first error that stops a
/// record from reading: a log that does not read draws nothing.
pub fn replay(log: &[u8]) -> Result<City, LogError> {
    replay_to(log, usize::MAX)
}

/// The city after the first `n` records of `log`.
pub fn replay_to(log: &[u8], n: usize) -> Result<City, LogError> {
    let mut city = City::new();
    for record in LogReader::new(log)?.take(n) {
        city.apply(&record?);
    }
    Ok(city)
}

/// `city` drawn at `now` into a new w by h frame.
pub fn draw(city: &City, now: u64, w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    let mut f = Frame::new(&mut px, w as usize, w, h).expect("a frame that fits");
    render(city, now, &mut f);
    px
}

/// SHA-256 over the pixels of the frame, little-endian.
pub fn frame_hash(px: &[u32]) -> String {
    let bytes: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
    nonos_hash::sha256(&bytes).iter().map(|b| format!("{b:02x}")).collect()
}
