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

//! Batteries and AC adapters: read from firmware, reported to the kernel for
//! MkBatteryStatus.

mod alarm;
mod bst_told;
pub mod heat;
pub(crate) mod info_odd;
mod levels;
mod levels_rule;
pub mod off;
mod presence_words;
mod read;
mod refresh;
mod report;
pub mod retry;
mod say;
mod state;
mod steady;
mod trace_say;
pub(crate) mod unread_words;
mod word;

pub use read::find;
pub use refresh::{all, notified, tick};
pub use report::send;
pub use state::Power;
pub use word::word;
