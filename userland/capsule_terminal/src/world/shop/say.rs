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

//! What the keeper says: a greeting that counts the shelf, and a word on
//! the listing picked, in the standing `market list` gives it.

use alloc::format;
use alloc::string::String;

use super::Shop;

impl Shop {
    pub(super) fn greeting(&self) -> String {
        match (self.bare, self.wares.len()) {
            (Some(why), _) => format!("Nothing on the shelf tonight: {why}."),
            (None, 0) => {
                String::from("The catalogue is signed, and empty. Come back after an update.")
            }
            (None, 1) => String::from("One listing tonight, signed like all of them."),
            (None, n) => format!("{n} listings tonight, every one signed. Pick one."),
        }
    }

    pub(super) fn remark(&self) -> &'static str {
        match self.picked().map(|w| w.standing) {
            Some("installed") => "That one is yours already. Enter writes `market info` for it.",
            Some("ready") => "That one installs here. Enter writes the order at your console.",
            Some("installing" | "removing") => {
                "That one is on its way. Enter writes `market info`."
            }
            Some("failed") => "That one failed last time. Enter writes the order to try again.",
            Some(_) => {
                "That one will not install here yet. Enter writes `market info`: it says why."
            }
            None => "",
        }
    }
}
