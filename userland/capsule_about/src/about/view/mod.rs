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

//! What the Proofs section shows and what the person is doing with it. The
//! board itself is judged in `data::proofs`; this holds the last one.

mod actions;
mod live;
mod moves;
mod page;
mod pages;

use alloc::string::String;
use alloc::vec::Vec;

use super::data::proofs::judge::facts::Facts;
use super::data::proofs::judge::programs::Row;
use super::data::proofs::judge::signed::Signed;
use super::data::proofs::judge::step::Item;
use super::data::proofs::judge::Board;
use super::data::proofs::live::Live;

pub use live::live_page;
pub use page::{Block, Page};
pub use pages::{program_page, step_page};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Board,
    Step(Item),
    Programs,
    /// One program, by its pid: the list may move while its page is open.
    Program(u32),
    Code,
    /// Check it yourself: the proofs of this boot verified in this window.
    Live,
}

pub struct Proofs {
    pub view: View,
    pub facts: Option<Facts>,
    pub signed: Signed,
    pub board: Option<Board>,
    /// The chosen line of the board, and of the program list.
    pub line: usize,
    pub program: usize,
    /// How far the open list or page is scrolled, in pixels.
    pub scroll: u32,
    /// What the last action came to, for the foot of the window.
    pub note: String,
    /// The TPM is to be asked on the next tick, not while a frame is drawn.
    pub ask: bool,
    /// A worker is out with the question.
    pub asking: bool,
    /// When the last answer came, and whether it settled something or may
    /// do so at once.
    pub(crate) answered: (u64, bool),
    /// The person was told what a copy holds; the next press copies.
    pub warned: bool,
    /// What Check it yourself came to, last time it ran.
    pub live: Live,
}

/// The lines of the program list: the way in to how they are checked, then
/// one a program.
pub const LIST_HEAD: usize = 1;

impl Default for Proofs {
    fn default() -> Self {
        Self::new()
    }
}

impl Proofs {
    pub fn new() -> Self {
        Proofs {
            view: View::Board,
            facts: None,
            signed: Signed::NotAsked,
            board: None,
            line: 0,
            program: 0,
            scroll: 0,
            note: String::new(),
            ask: true,
            asking: false,
            answered: (0, true),
            warned: false,
            live: Live::Idle,
        }
    }

    pub fn rows(&self) -> &[Row] {
        self.board.as_ref().map_or(&[], |b| &b.programs[..])
    }

    /// The page on show, or `None` on the board, the list and the code.
    pub fn page(&self) -> Option<Page> {
        let board = self.board.as_ref()?;
        match self.view {
            View::Step(item) => board.step(item).map(|s| step_page(s, board.keys)),
            View::Program(pid) => {
                let row = self.rows().iter().find(|r| r.pid == pid);
                row.map(|r| program_page(r, board.keys))
            }
            View::Live => Some(live_page(&self.live, self.facts.as_ref(), board.keys)),
            _ => None,
        }
    }

    /// The items of the board in the order it draws them.
    pub fn items(&self) -> Vec<Item> {
        self.board.as_ref().map_or_else(Vec::new, |b| b.steps().map(|s| s.item).collect())
    }
}
