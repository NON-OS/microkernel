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

//! The screens of the two wallets on the new frame (look/): the welcome,
//! and the home, send, review, receive and settings of each side.

pub mod actions;
pub mod activity;
pub mod activity_payout;
pub mod activity_press;
pub mod activity_rows;
mod activity_said;
pub mod activity_shield;
pub mod backup;
pub mod button_flow;
pub mod cells;
pub mod chips;
pub mod cost;
mod fee_line;
pub mod field;
mod figure;
pub mod frame;
pub mod home_absent;
pub mod home_private;
pub mod home_public;
pub mod notes;
mod notes_kept;
pub mod notes_rows;
pub mod notice;
mod notices;
pub mod on_way;
pub mod pinned;
mod pool_words;
mod proving;
pub mod receive;
mod receive_col;
pub mod remove;
pub mod restore;
pub mod review_box;
pub mod review_call;
pub mod review_private;
pub mod review_public;
mod seen_by;
pub mod send_private;
pub mod send_public;
pub mod settings;
mod settings_rows;
mod sign_row;
mod split;
mod stops;
pub mod table;
pub mod unfinished;
pub mod welcome;
