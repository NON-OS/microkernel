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

//! The kernel is read into one buffer, not two (loader/file/read.rs).

const READ: &str = include_str!("../../src/loader/file/read.rs");

fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn the_kernel_is_read_into_the_buffer_handed_back() {
    let read = flat(READ);
    let body = &read[read.find("pubfnread_regular_file").expect("read_regular_file")..];
    let body = &body[..body.find("pubfnread_file_chunked").expect("chunked")];
    assert!(!body.contains("allocate_pages"), "a second copy beside the one handed back");
    assert!(body.contains("result.try_reserve_exact(file_size).is_err()"));
    assert!(body.contains("file.read(&mutresult[total_read..])"));
}
