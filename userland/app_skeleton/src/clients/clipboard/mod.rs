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

mod clear;
mod clear_if;
mod copy;
mod generation;
mod paste;
mod paste_line;

pub use clear::clipboard_clear;
pub use clear_if::clipboard_clear_if;
pub use copy::clipboard_copy;
pub use generation::clipboard_generation;
pub use paste::{clipboard_paste, clipboard_paste_held};
pub use paste_line::clipboard_paste_line;
