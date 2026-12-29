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

//! What was carried, and what was not, for the screen that says so.

use nonos_policy_proto::setup_record::Answers;

use crate::store::StoreImage;

pub struct Carried {
    /// The new disk's store, ready to write.
    pub store: StoreImage,
    /// Setup's answers, when this boot holds them.
    pub answers: Option<Answers>,
    /// Signed programs carried, each as its four files.
    pub programs: usize,
    /// Signed programs past what vfs loads, and their bytes.
    pub left_out: usize,
    pub left_out_bytes: u64,
    /// Signed programs not carried for another reason: a file the vfs
    /// listed and would not return, or a path the store's table cannot hold.
    pub skipped: usize,
    /// Files the Linux programs read, carried before them: a standard
    /// library, the link table. And those the store had no room for, which
    /// the screen says (describe/shared.rs).
    pub data: usize,
    pub data_left_out: usize,
    /// Files the vfs listed in those trees and would not return whole, or
    /// whose path the store cannot hold.
    pub data_unread: usize,
    /// Files under /linux/ a session made or changed, which stay on the
    /// stick: the new disk has them as the image laid them or not at all.
    pub data_changed: usize,
    /// The wallpapers kept at setup that were carried, and those that could
    /// not be.
    pub wallpapers: super::Wallpapers,
}

impl Carried {
    /// What the install would lose of the files programs read, in plain
    /// words, or None when every file listed was carried. A program the
    /// store has no room for is left out whole and said on the screen; a
    /// file a carried program reads is never left out quietly, so the
    /// install fails instead.
    pub fn lost(&self) -> Option<alloc::string::String> {
        let n = self.data_left_out + self.data_unread;
        let plural = if n == 1 { "" } else { "s" };
        (n > 0).then(|| {
            alloc::format!(
                "{n} file{plural} the running system holds for its programs could not be carried \
                 ({} past the room of the store, {} not read)",
                self.data_left_out,
                self.data_unread
            )
        })
    }
}
