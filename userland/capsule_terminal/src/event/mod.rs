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

mod accept_suggestion;
mod assignments;
mod bool_to_outcome;
mod clip;
pub(crate) mod complete;
pub mod complete_path;
pub(crate) mod cooked;
mod cooked_kill;
mod copy_line;
mod echo_line;
mod fg_cooked;
mod fg_input;
mod fg_keys;
mod find_bar;
mod find_seek;
mod interrupt;
mod key_first;
pub(crate) mod keymap;
pub mod language_wait;
mod on_ctrl;
mod on_down;
mod on_enter;
mod on_event;
mod on_key;
mod on_nav;
mod on_printable;
mod on_tab;
mod on_up;
mod paste_clean;
mod paste_clipboard;
pub mod paste_lines;
mod paste_program;
mod pause_key;
mod print_started;
mod readline;
mod run_line;
pub(crate) mod search;
pub(crate) mod search_edit;
mod theme_keys;
mod word_candidates;

pub use fg_input::send as send_to_program;
pub use language_wait::tick as language_tick;
pub use on_enter::on_enter;
pub use on_event::on_event;
pub use paste_lines::tick as paste_tick;
