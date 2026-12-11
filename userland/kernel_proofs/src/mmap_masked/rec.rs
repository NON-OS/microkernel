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

//! A recorder of every step the MkMmap loop takes, and a run of it.

use super::map_loop::{map_loop, MapOps};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Serve,
    Window,
    Alloc(u32),
    Zero(u32),
    Map(usize, u32),
    Free(u32),
    Rollback(usize),
}

#[derive(Default)]
pub(super) struct Rec {
    pub(super) steps: Vec<Step>,
    pub(super) next: u32,
    /// The allocation, or the map, that fails: by page index.
    pub(super) fail_alloc: Option<usize>,
    pub(super) fail_map: Option<usize>,
    /// The frame, by page index, that cannot be cleared.
    pub(super) fail_zero: Option<usize>,
    pub(super) allocs: usize,
}

impl MapOps for Rec {
    type Frame = u32;
    fn serve_shootdowns(&mut self) {
        self.steps.push(Step::Serve);
    }
    fn window(&mut self) {
        self.steps.push(Step::Window);
    }
    fn allocate(&mut self) -> Option<u32> {
        let i = self.allocs;
        self.allocs += 1;
        if self.fail_alloc == Some(i) {
            return None;
        }
        self.next += 1;
        self.steps.push(Step::Alloc(self.next));
        Some(self.next)
    }
    fn zero(&mut self, f: u32) -> bool {
        self.steps.push(Step::Zero(f));
        self.fail_zero != Some(f as usize - 1)
    }
    fn map(&mut self, i: usize, f: u32) -> bool {
        self.steps.push(Step::Map(i, f));
        self.fail_map != Some(i)
    }
    fn free(&mut self, f: u32) {
        self.steps.push(Step::Free(f));
    }
    fn rollback(&mut self, mapped: usize) {
        self.steps.push(Step::Rollback(mapped));
    }
}

pub(super) fn run(pages: usize, rec: &mut Rec) -> bool {
    map_loop(rec, pages)
}
