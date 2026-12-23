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

//! A detail page as data, so what it says is proven apart from how it is
//! drawn.

use alloc::string::String;
use alloc::vec::Vec;

use crate::about::data::proofs::judge::state::State;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// A label and a sentence or two.
    Text(&'static str, String),
    /// A label and a value, set in the mono face and never cut.
    Value(&'static str, String),
    /// What to type on another machine.
    Command(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub title: String,
    pub state: State,
    pub word: &'static str,
    pub reason: String,
    pub blocks: Vec<Block>,
}
