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

//! The models: the ABI every engine honours, and the two behind it: Tide,
//! the NONOS engine, in process, and the server of llama.cpp.

mod abi;
mod http;
mod llama;
mod route;
mod server;
mod tide;
mod tide_ask;
mod tide_cache;
mod tide_open;
mod tide_spent;

pub use abi::{Answer, Ask, Engine, EngineError, Message, Speaker};
pub use llama::{Llama, ModelFile};
pub use route::Engines;
pub use tide::Tide;
pub use tide_spent::Spent;
