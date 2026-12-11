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
//! Each model on the engine its models line names: Tide, the NONOS engine,
//! or the server of llama.cpp. A run may hold both, a role on each.

use super::abi::{Answer, Ask, Engine, EngineError};
use super::llama::Llama;
use super::tide::Tide;

pub struct Engines {
    pub llama: Llama,
    pub tide: Tide,
}

impl Engine for Engines {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
        match self.tide.serves(ask.model) {
            true => self.tide.ask(ask),
            false => self.llama.ask(ask),
        }
    }
}
