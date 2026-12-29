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

mod bottom_band;
mod close;
mod focus;
mod hand;
mod maximize;
mod minimize;
mod move_window;
mod open;
mod pass;
mod place;
mod popup;
mod raise;
mod resize;

pub use bottom_band::bottom_band;
pub use close::window_close;
pub use focus::window_focus;
pub use hand::focus_hand;
pub use maximize::window_maximize;
pub use minimize::{window_minimize, window_restore};
pub use move_window::window_move;
pub use open::{window_open, WindowPlacement, TAKES_HALF};
pub use pass::focus_pass;
pub use place::window_place;
pub use popup::{
    popup_body, popup_done, popup_open, PopupPlacement, PopupSpec, POPUP_BODY_LEN, POPUP_GRAB,
};
pub use raise::window_raise;
pub use resize::window_resize;
