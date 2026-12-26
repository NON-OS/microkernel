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

//! A kernel the loader finds but cannot read whole is said as that, not as
//! one never found, and it is read into one buffer, not two
//! (loader/file/load.rs, read.rs, boot/kernel/load.rs).

use crate::loader::file_types::FileLoadError::{self, *};

const LOAD: &str = include_str!("../../src/loader/file/load.rs");
const READ: &str = include_str!("../../src/loader/file/read.rs");
const KERNEL: &str = include_str!("../../src/boot/kernel/load.rs");

fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn only_a_missing_file_sends_the_search_on() {
    let on: [FileLoadError; 3] = [NoFilesystem, FileNotFound, NotRegularFile];
    let found: [FileLoadError; 6] =
        [OpenVolumeFailed, OpenFailed, InfoFailed, TooLarge, AllocationFailed, ReadFailed];
    assert!(on.iter().all(FileLoadError::not_there));
    assert!(found.iter().all(|e| !e.not_there()), "{found:?}");
}

#[test]
fn a_kernel_found_but_not_read_stops_the_search_and_says_so() {
    let load = flat(LOAD);
    let body = &load[load.find("pubfnload_kernel_binary").expect("load_kernel_binary")..];
    assert!(body.contains("Err(e)if!e.not_there()=>{"));
    assert!(body.contains("returnErr(e);"));
    let kernel = flat(KERNEL);
    assert!(kernel.contains("Err(e)ife.not_there()=>{"));
    assert!(kernel.contains("show_error_screen(b\"Kernelnotread\");"));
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
