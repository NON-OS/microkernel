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

mod constants;
mod press_outside;
mod query_focus;
mod query_topmost;
mod route_focus;
mod subscribe;
mod types;

pub use press_outside::press_outside;
pub use query_focus::query_focus;
pub use query_topmost::query_topmost;
pub use route_focus::route_focus;
pub use subscribe::{running, subscribe};
pub use types::Target;
