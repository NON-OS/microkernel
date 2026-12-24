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

//! Opening what comes back: a reply arrives on one of the blocks the client handed
//! out, sealed under the key of that block.

mod assembly;
mod held;
mod message;
mod open;
mod reassemble;
mod types;

pub use held::{forget as forget_sets, FORWARDED, REPLIES};
pub use message::{reply_message, Reply};
pub use open::open_reply;
pub use reassemble::{Collected, Reassembly, MESSAGE_MAX};
pub use types::RECIPIENT_BYTES;
