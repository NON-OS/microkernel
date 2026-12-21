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

//! The token of the vfs spawn carries nothing but its kind.

use super::ToolchainReader;

#[test]
fn the_vfs_token_is_a_marker_of_no_size() {
    let token = Some(ToolchainReader::vfs());
    assert_eq!(core::mem::size_of::<ToolchainReader>(), 0);
    assert!(token.is_some());
}
