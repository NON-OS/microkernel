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

mod entries;
mod input;
mod keys;
mod model;
mod nav;
mod ready;
mod render;
mod run;
mod start_rule;
mod state;
mod watch;

pub use run::{default_action, run};
pub use start_rule::{start_for, Start};
pub use watch::{asked, menu_left, plan, started_quiet, watch};
