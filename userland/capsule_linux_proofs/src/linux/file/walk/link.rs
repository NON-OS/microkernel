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

//! The link at a name, for the walk a call makes (walk/link.rs host
//! double): the link table of the family alone. The capsule also walks through
//! the links /proc and /dev make (synth), which the host has none of; a
//! the table of the guest can name any path, /proc ones included, so every
//! shape of link the walk meets is still reachable from it.

use alloc::vec::Vec;

use crate::linux::guest::Guest;

pub(super) fn link_at(guest: &Guest, at: &[u8]) -> Option<Vec<u8>> {
    guest.links.target(at)
}
