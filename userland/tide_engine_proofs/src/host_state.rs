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
//! What the service proofs' host holds: the model files a test keeps, the
//! runners open on them, the vault, the clock, the event log and the
//! processes that have exited.

use crate::tests::hibernate::Shelf;
use std::cell::Cell;
use tide_engine::engine::Resident;
use tide_engine::model::{Config, ModelRefs, Resident as Whole};

/// A model file a test keeps for the host to open.
pub struct Kept<'a> {
    pub store: Whole<'a>,
    pub cfg: Config,
    pub refs: ModelRefs,
    pub sha256: [u8; 32],
}

pub struct Tiny<'a> {
    pub kept: &'a [Kept<'a>],
    pub runners: Vec<(u32, Resident<'a>)>,
    pub shelf: Shelf,
    pub clock: Cell<u64>,
    /// Records logged: kind, source, body.
    pub events: Vec<(u16, u16, Vec<u8>)>,
    /// Processes that have exited.
    pub dead: Vec<u32>,
    /// Whether it reads a vocabulary: each byte its own token, and 300, 301
    /// and 302 the start of a turn, the turn of the assistant and its end.
    pub words: bool,
}

impl<'a> Tiny<'a> {
    pub fn new(kept: &'a [Kept<'a>]) -> Tiny<'a> {
        Tiny {
            kept,
            runners: Vec::new(),
            shelf: Shelf::default(),
            clock: Cell::new(0),
            events: Vec::new(),
            dead: Vec::new(),
            words: false,
        }
    }
}
