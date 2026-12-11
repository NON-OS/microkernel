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

//! Where a local listing is kept: one file a listing, named by its id. Only
//! an id of `community.` and then a-z, 0-9 and '-' becomes a file name, so no
//! id can name a path outside the tree or one file for two listings.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

pub const DIR: &[u8] = b"/nonos/marketplace/local";
pub const KEYS_PATH: &[u8] = b"/nonos/marketplace/local/trusted.keys";
/// The tree with its closing slash, as a listing of it names each file.
pub const PREFIX: &str = "/nonos/marketplace/local/";
pub const LISTINGS_MAX: usize = 16;

const COMMUNITY: &str = "community.";
const SUFFIX: &str = ".bin";
/// Short enough that a path stays well under the 255 bytes vfs takes.
const ID_MAX: usize = 128;

pub fn safe_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix(COMMUNITY) else { return false };
    let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    !rest.is_empty() && id.len() <= ID_MAX && rest.bytes().all(plain)
}

/// The file `id` is kept in, when it is a safe file name.
pub fn listing_path(id: &str) -> Option<String> {
    safe_id(id).then(|| [PREFIX, id, SUFFIX].concat())
}

/// The listing id a path of the tree is the file of, if it is one.
pub fn listing_id(path: &str) -> Option<&str> {
    let id = path.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
    safe_id(id).then_some(id)
}

/// The listings to read back from a listing of the tree: each id once, in
/// name order, at most `LISTINGS_MAX`.
pub fn listing_ids(paths: &[String]) -> Vec<&str> {
    let mut ids: Vec<&str> = paths.iter().filter_map(|p| listing_id(p)).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.truncate(LISTINGS_MAX);
    ids
}
