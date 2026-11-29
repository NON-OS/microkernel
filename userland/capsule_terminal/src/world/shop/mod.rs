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

//! The market stall's counter: the keeper and the shelf. Opening it reads
//! the market capsule's signed catalogue, as `market list` does; picking a
//! listing writes the order, `market install <id>` or `market info <id>`,
//! at the console's prompt, where it runs only when Enter is pressed. The
//! keeper decides nothing: the kernel and the market do, as in the shell.

mod keys;
mod paint;
mod say;

use alloc::vec::Vec;

use crate::command::builtin::market::shelf::{wares, Ware};

#[derive(Default)]
pub struct Shop {
    pub open: bool,
    wares: Vec<Ware>,
    /// Why the shelf is bare, when the market did not answer.
    bare: Option<&'static str>,
    row: usize,
    /// The order written, for the terminal to type at the prompt.
    pub typed: Option<Vec<u8>>,
}

impl Shop {
    pub fn open(&mut self) {
        (self.open, self.row) = (true, 0);
        match wares() {
            Ok(w) => (self.wares, self.bare) = (w, None),
            Err(why) => (self.wares, self.bare) = (Vec::new(), Some(why)),
        }
    }

    fn picked(&self) -> Option<&Ware> {
        self.wares.get(self.row)
    }

    /// The order for the picked listing: install what this machine will
    /// install, and read about anything else.
    fn order(&self) -> Option<Vec<u8>> {
        let w = self.picked()?;
        let verb: &[u8] = match w.standing {
            "ready" | "failed" => b"market install ",
            _ => b"market info ",
        };
        Some([verb, &w.id].concat())
    }
}
