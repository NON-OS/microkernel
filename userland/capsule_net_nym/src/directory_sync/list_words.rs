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

//! Why a node list from the directory was not taken, in words. Each is
//! said once, where the list is refused; the table in hand, or none,
//! stays, so no route is drawn through a list that was refused.

/// The answer was a redirect or an error page, not a node list.
pub const NOT_A_LIST: &[u8] = b"the directory answered with something other than a node list";
/// Not one node in the answer could be read.
pub const NO_NODE: &[u8] = b"no node in the directory's answer could be read";
/// The mix list lacks a layer, so a route cannot be drawn through it.
pub const LAYER_MISSING: &[u8] = b"the node list is missing a mix layer, so no route can be drawn";
/// The store refused the list: no clock to date it, empty, too long, or
/// no newer than the one in hand.
pub const NOT_INSTALLED: &[u8] =
    b"the node list was not installed: it is undated, empty, too long, or no newer than the one in hand";
/// There is no network lease, so the directory was not asked.
pub const NO_LEASE: &[u8] = b"there is no network lease yet, so the directory was not asked";
