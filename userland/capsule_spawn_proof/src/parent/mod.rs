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

//! The parent half of the spawn proof: one check per line.

mod children;
mod create_meta;
mod file_meta;
mod files;
mod limits;
mod links;
mod mappings;
mod output;
mod refusals;
mod rename;
mod run;
mod socket2;
mod stdin;
mod store;
mod tcp;
mod tree;
mod vfs_link;

pub use run::run;
pub(crate) use run::SELF;
