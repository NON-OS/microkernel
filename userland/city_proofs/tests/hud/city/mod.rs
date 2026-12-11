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
//! The capsule modes, display and timeline, mounted whole at the paths they have in
//! capsule_city, so `crate::city::mode` names the same module here.

#[path = "../../../../capsule_city/src/city/fault.rs"]
pub mod fault;
#[path = "../../../../capsule_city/src/city/feet.rs"]
pub mod feet;
#[path = "../../../../capsule_city/src/city/hud/mod.rs"]
pub mod hud;
#[path = "../../../../capsule_city/src/city/mode.rs"]
pub mod mode;
#[path = "../../../../capsule_city/src/city/timeline.rs"]
pub mod timeline;
