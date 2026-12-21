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

//! The PMKSA cache: one entry for each access point of a network, held
//! in memory for this boot only, looked up for a fast rejoin, and
//! forgotten.

mod cache;
mod entry;
mod forget;
mod places;
mod tag;

pub use cache::{PmksaCache, PMKSA_MAX, PMK_LIFETIME_MS};
pub use entry::Pmksa;
pub use tag::Tag;
