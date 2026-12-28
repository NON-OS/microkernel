// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

extern crate alloc;

use alloc::vec::Vec;
use uefi::prelude::*;
use uefi::proto::media::file::{File, FileAttribute, FileMode, FileType};
use uefi::CStr16;

use crate::log::logger::{log_error, log_info};

use super::read::read_regular_file;
use super::reading::reading;
use super::types::{FileLoadError, FileResult};
use super::volumes::first_root;

/// The file at `path`, from the loader volume first, then any other. A file
/// on no volume is `FileNotFound` and said by no line here: most files asked
/// for are optional (the trailer, the approvals, the firmware package), and
/// the one that is not, the kernel, says its own miss (load_kernel_binary).
pub fn load_file_from_esp(system_table: &SystemTable<Boot>, path: &CStr16) -> FileResult<Vec<u8>> {
    let bs = system_table.boot_services();
    reading(bs, path, || find_and_read(bs, path))
}

fn find_and_read(bs: &BootServices, path: &CStr16) -> FileResult<Vec<u8>> {
    // A read that fails through a kept root is answered as the device
    // failing, so a root gone stale is opened again (volumes.rs); a read that
    // fails through the root opened again is the read failing.
    let found = first_root(bs, |root, last| {
        let file_handle = root.open(path, FileMode::Read, FileAttribute::empty())?;
        let Ok(file_type) = file_handle.into_type() else {
            log_error("file", "Failed to determine file type");
            return Ok(Err(FileLoadError::NotRegularFile));
        };
        let FileType::Regular(mut regular_file) = file_type else {
            log_error("file", "Path is not a regular file");
            return Ok(Err(FileLoadError::NotRegularFile));
        };
        match read_regular_file(&mut regular_file, bs) {
            Err(FileLoadError::ReadFailed) if !last => Err(Status::DEVICE_ERROR.into()),
            done => Ok(done),
        }
    });
    match found {
        Ok(Some(done)) => done,
        Ok(None) => Err(FileLoadError::FileNotFound),
        Err(e) => {
            log_error("file", "No filesystem handles found");
            Err(e)
        }
    }
}

pub fn load_kernel_binary(system_table: &SystemTable<Boot>) -> FileResult<Vec<u8>> {
    log_info("file", "Searching for kernel binary...");
    let paths = [
        ("Trying \\EFI\\nonos\\kernel.bin", uefi::cstr16!("\\EFI\\nonos\\kernel.bin")),
        ("Trying \\EFI\\nonos\\nonos_kernel", uefi::cstr16!("\\EFI\\nonos\\nonos_kernel")),
        ("Trying \\nonos_kernel", uefi::cstr16!("\\nonos_kernel")),
        ("Trying \\kernel.bin", uefi::cstr16!("\\kernel.bin")),
    ];
    for (said, path) in paths {
        log_info("file", said);
        match load_file_from_esp(system_table, path) {
            Ok(data) => {
                log_info("file", "Kernel found and loaded");
                return Ok(data);
            }
            // A kernel found but not read whole is said as that, not as one
            // never found.
            Err(e) if !e.not_there() => {
                log_error("file", "Kernel found but not read whole");
                return Err(e);
            }
            Err(_) => {}
        }
    }

    log_error("file", "Kernel not found at any expected path");
    Err(FileLoadError::FileNotFound)
}

pub fn file_exists(system_table: &SystemTable<Boot>, path: &CStr16) -> bool {
    let bs = system_table.boot_services();
    first_root(bs, |root, _| root.open(path, FileMode::Read, FileAttribute::empty()).map(|_| ()))
        .is_ok_and(|f| f.is_some())
}
