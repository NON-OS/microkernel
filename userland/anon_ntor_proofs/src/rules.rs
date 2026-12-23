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

//! The manager's self-contained rules, mounted from the capsule source.

#[path = "../../capsule_net_anon/src/manager/availability_rule.rs"]
pub mod availability_rule;
#[path = "../../capsule_net_anon/src/manager/body_room.rs"]
pub mod body_room;
#[path = "../../capsule_net_anon/src/manager/body_step.rs"]
pub mod body_step;
#[path = "../../capsule_net_anon/src/manager/cert_rule.rs"]
pub mod cert_rule;
#[path = "../../capsule_net_anon/src/manager/guard_rule.rs"]
pub mod guard_rule;
#[path = "../../capsule_net_anon/src/manager/refresh_rule.rs"]
pub mod refresh_rule;
