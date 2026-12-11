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

//! Talking to the market capsule.

mod detail;
mod failure;
mod kec;
mod list;
mod logo;
mod policy;
mod price;
mod ready;
mod rebuilt;
mod release;
mod reviews;
mod service;
mod wire;

pub use detail::{fetch as get_app, Detail};
pub use failure::Failure;
pub use kec::Kec;
pub use list::fetch as list_apps;
pub use logo::{fetch as get_logo, Logo};
pub use policy::fetch as get_linux_policy;
pub use price::fetch as get_price;
pub use ready::{fetch as install_ready, Readiness, GATES};
pub use rebuilt::fetch as get_rebuilt;
pub use release::{fetch as get_release, Release};
pub use reviews::fetch as get_reviews;
pub use service::{next_id, port};
