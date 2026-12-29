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

pub mod bottom_band;
pub(crate) mod focus_asker;
pub mod focus_grant;
pub mod focus_hand;
pub mod focus_pass;
pub mod health;
pub mod lifecycle_subscribe;
pub mod popup_open;
pub mod query_focus;
pub mod query_topmost;
pub mod route_focus;
mod shell_pid;
pub(crate) mod u32_at;
pub mod window_close;
pub mod window_focus;
pub mod window_maximize;
pub mod window_minimize;
pub mod window_move;
pub mod window_open;
pub mod window_place;
pub mod window_raise;
pub mod window_resize;
pub mod window_restore;
