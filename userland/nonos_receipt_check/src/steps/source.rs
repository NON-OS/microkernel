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
//! Step 2, source: with the source of the bundle, its tree hash is link 2, and
//! every sealed test is in it at its sealed bytes.

use alloc::vec::Vec;

use nonos_receipt::{Attachments, Source};

use crate::hashes::tree_hash;
use crate::report::{Note, Status};
use crate::why::Why;

pub fn source(s: &Source, a: &Attachments) -> (Status, Vec<Note>) {
    let Some(files) = &a.source else {
        return (Status::Pass, Vec::from([Note::SourceNotGiven]));
    };
    if tree_hash(files) != Some(s.tree_hash) {
        return (Status::Fail { field: "tree_hash", why: Why::Differs }, Vec::new());
    }
    let in_tree =
        |t: &nonos_receipt::File| files.iter().any(|f| f.path == t.path && f.bytes == t.bytes);
    match a.test_files.iter().all(in_tree) {
        true => (Status::Pass, Vec::new()),
        false => (Status::Fail { field: "sealed_paths", why: Why::Differs }, Vec::new()),
    }
}
