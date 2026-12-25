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

//! The proofs, grouped by what they hold.

mod blit;
mod colour;
mod direct;
mod display;
mod display_notice_tests;
mod flush_budget_tests;
mod many_core_tests;
mod map_answer_tests;
mod pace_drag_tests;
mod pace_sim;
mod pace_tests;
mod present_note_tests;
#[path = "../../../compositor/src/refusal_note.rs"]
pub(crate) mod refusal_note;
mod refusal_note_tests;
mod rejected_tests;
pub(crate) mod requests;
mod scene;
mod sizes;
mod stall_tests;
mod swap;
mod trace;
mod trusted;
mod turn_watch_tests;
mod wire;
