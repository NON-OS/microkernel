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
//! the parts of tide-serve: its command line, just enough HTTP, the chat
//! request and answer as JSON, the two halves of a request on the engine, and
//! the loop that carries many through the waves.

pub mod args;
pub mod ask;
mod ask_finish;
pub mod chat;
pub mod chat_reply;
pub mod http;
pub mod listen;
pub mod serve;
#[cfg(test)]
mod tests;
