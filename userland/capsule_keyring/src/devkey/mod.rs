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
//! The developer key of this machine and the local listings it seals for
//! the Agora (README, Developer key).

mod audit;
mod callers;
mod consent;
mod derive;
mod flow;
mod handle;
mod handle_publish;
mod kept;
mod pending;
mod publish;
mod quote;
mod quote_call;
mod release;
mod serial;
mod table;

pub use handle::handle;
pub use nonos_devkey::wire::OPS;
