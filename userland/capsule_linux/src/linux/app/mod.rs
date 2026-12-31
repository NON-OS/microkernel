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

//! App identity and grants: binding, the bind/dial gate, home keys and start args.

mod args_listed;
mod bind;
mod bound_line;
mod calls;
mod choose;
mod family;
mod gate;
mod home_key;
mod home_listings;
mod identity;
mod identity_box;
mod identity_exec;
mod listed;
mod made_here;
mod reach;
mod rules;
mod serve_rule;

pub use bind::{bind, bind_built_in};
pub use calls::{outside, undeclared};
pub use family::{grant, home, listing, made_here, models};
pub use gate::{granted, inet, may_bind, may_dial, refuse, serve_at};
pub use home_key::home_key;
pub use home_listings::BUILDS as BUILD_HOMES;
pub use home_listings::LARGER as LARGER_HOMES;
pub use identity::AppIdentity;
pub use listed::start_args;
