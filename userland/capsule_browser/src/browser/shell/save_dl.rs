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

//! Saving a download into the Downloads folder, the steps alone: the folder
//! is a `Folder`, the file server's in the capsule (save_vfs.rs), so the
//! proofs walk every path a save can take against a folder of their own.

use alloc::string::String;
use alloc::vec::Vec;

use super::dl_name::unique_name;
use super::dl_words::unkept;
use super::types::Kept;

/// Names tried when another writer takes each free one first.
pub const TRIES: usize = 4;
/// The refusal of a save that found every name it tried taken.
pub const ALL_TAKEN: &str = "already exists";

/// The folder a download is saved into.
pub trait Folder {
    /// Ready to take a file: there, and its server answering.
    fn ready(&mut self) -> Result<(), &'static str>;
    /// The names of what the folder holds now.
    fn names(&mut self) -> Result<Vec<String>, &'static str>;
    /// Write `body` as a new file `name`, all of it or none: false when
    /// a file of that name is there already. A write that fails part way
    /// leaves no file.
    fn write_new(&mut self, name: &str, body: &[u8]) -> Result<bool, &'static str>;
    /// Keep the file `name` past this boot.
    fn keep(&mut self, name: &str) -> Result<(), &'static str>;
    /// Take the file `name` away again.
    fn remove(&mut self, name: &str);
}

/// Writes `body` into `folder` under `name`, or under the first free
/// `name (N)` when that is taken. Returns the name it was saved as, and
/// whether the disk keeps it or this boot alone does.
/// A save refused part way leaves no file: a write that fails removes what
/// it made, and a disk with no room removes the copy in memory as well.
pub fn save_in<F: Folder>(
    folder: &mut F,
    name: &str,
    body: &[u8],
) -> Result<(String, Kept), &'static str> {
    folder.ready()?;
    let mut taken = folder.names()?;
    for _ in 0..TRIES {
        let file = unique_name(&taken, name);
        if !folder.write_new(&file, body)? {
            taken.push(file);
            continue;
        }
        let kept = folder.keep(&file);
        if let Some(err) = unkept(kept) {
            folder.remove(&file);
            return Err(err);
        }
        /* A keep refused for any other cause (a boot that keeps nothing, no
         * disk) leaves the file in memory until the computer shuts down. */
        return Ok((file, if kept.is_ok() { Kept::Disk } else { Kept::ThisBoot }));
    }
    Err(ALL_TAKEN)
}
