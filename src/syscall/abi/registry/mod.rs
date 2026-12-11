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

//! `REGISTRY`: the syscall ABI as a slice of per-domain tables (four Mk
//! tables, crypto, admin, graphics), flattened by the lookups.

mod admin;
mod crypto;
mod graphics;
mod mk;
mod mk2;
mod mk3;
mod mk4;

use super::AbiEntry;

// Source of truth for the active NØNOS syscall ABI, organized by
// domain. The aggregator is a slice-of-slices so each domain table
// is owned by its own file; `lookup_id` flattens.
pub const REGISTRY: &[&[AbiEntry]] = &[
    mk::ENTRIES,
    mk2::ENTRIES,
    mk3::ENTRIES,
    mk4::ENTRIES,
    crypto::ENTRIES,
    admin::ENTRIES,
    graphics::ENTRIES,
];
