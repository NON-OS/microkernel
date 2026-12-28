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

pub mod asker;
pub mod dismiss;
pub mod focus_grant;
pub mod grant;
pub mod granted;
pub mod hand_off;
pub mod hit_test;
pub mod model;
pub mod notice;
pub mod owed_keys;
pub mod press;
pub mod target;

pub use dismiss::closed_by_press;
pub use focus_grant::{Asker, Grants, Target};
pub use grant::{may_take, Holder};
pub use granted::granted_window;
pub use hand_off::hand_off;
pub use hit_test::topmost_hit_at;
pub use model::FocusModel;
pub use press::press_focus;
