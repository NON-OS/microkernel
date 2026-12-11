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

//! Surface sharing: naming a receiver, attach with its frame mapping,
//! rights and permits, write sharing, self attach and the answerable pid;
//! exports `share_surface`, `attach_surface` and the revokes.

pub(crate) mod answerable;
mod attach_frames;
mod attach_surface;
mod descriptor;
mod existing;
mod map_frames;
mod map_pages;
mod owned;
mod permit;
mod rights;
mod rights_attach;
mod rights_rule;
pub(super) mod rule;
mod self_attach;
mod share_surface;

pub use attach_surface::attach_surface;
pub(crate) use rights::may_write;
pub use rights::{owner_releases, revoke, revoke_pid};
pub(crate) use rights_rule::share_write;
pub use share_surface::share_surface;
