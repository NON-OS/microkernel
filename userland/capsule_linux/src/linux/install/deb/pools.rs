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

//! Which archive a .deb comes from. Kali's mirror holds the files its
//! rolling index names today, and a newer upload replaces a file within
//! weeks; the dated archive (source.rs, kept) holds every file of Kali's
//! quarterly snapshots, which is where a listing's pins are taken from. A
//! pinned file is asked of the dated archive first and of the mirror after,
//! and the first that gives it is taken. Whichever gives it, its bytes are
//! still held to the SHA-256 its pin or the signed index names (fetch.rs).

/// The first body `get` gives from `sources`, asked in their order.
pub fn first<S, T>(sources: &[S], get: impl FnMut(&S) -> Option<T>) -> Option<T> {
    sources.iter().find_map(get)
}
