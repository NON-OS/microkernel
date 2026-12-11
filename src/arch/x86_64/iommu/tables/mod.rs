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

//! VT-d table plumbing: root and context entries, frame allocation and
//! views, second-level PTEs, walks, publishing writes to the unit, entry
//! pairs, and table release.

pub mod context;
pub mod frame;
pub mod frames_of;
pub mod free;
pub mod out_of_frame;
pub mod pair;
pub mod publish;
pub mod release;
pub mod release_walk;
pub mod root;
pub mod sl_pte;
pub mod touched;
pub mod view;
pub mod walk;
