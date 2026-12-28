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

//! Which of the running medium's firmware files an install carries, and
//! what serial says of each it goes without: every file present goes with
//! its licence; a missing or unreadable one is named and the rest still go;
//! files never go without the licence, nor the licence alone; and a medium
//! with no package says so in one line.

use nonos_disk::{firmware_to_carry, FirmwareSlot, FIRMWARE_NAMES};

const DATA: &[u8] = b"firmware bytes";

fn all_read() -> [FirmwareSlot<'static>; 9] {
    [FirmwareSlot::Read(DATA); 9]
}

fn names(files: &[nonos_disk::FirmwareFile<'_>]) -> Vec<String> {
    files.iter().map(|f| f.name.to_string()).collect()
}

#[test]
fn a_whole_package_goes_with_its_licence() {
    let (files, lines) = firmware_to_carry(&all_read());
    assert_eq!(names(&files), FIRMWARE_NAMES.map(String::from));
    assert!(files.iter().all(|f| f.data == DATA));
    assert_eq!(lines, ["[INSTALL] firmware: 9 files carried to the installed disk"]);
}

#[test]
fn a_medium_with_no_package_says_so_once() {
    let (files, lines) = firmware_to_carry(&[FirmwareSlot::Absent; 9]);
    assert!(files.is_empty());
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("carries no firmware package"), "{lines:?}");
    let (files, _) = firmware_to_carry(&[FirmwareSlot::Read(b""); 9]);
    assert!(files.is_empty(), "empty files are no package");
}

#[test]
fn a_missing_file_is_named_and_the_rest_still_go() {
    let mut slots = all_read();
    slots[4] = FirmwareSlot::Absent;
    let (files, lines) = firmware_to_carry(&slots);
    assert_eq!(files.len(), 8);
    assert!(!names(&files).contains(&FIRMWARE_NAMES[4].to_string()));
    assert_eq!(
        lines[0],
        format!(
            "[INSTALL] firmware: {} is not on this medium; the installed disk goes without it",
            FIRMWARE_NAMES[4]
        )
    );
    assert_eq!(lines[1], "[INSTALL] firmware: 8 files carried to the installed disk");
}

#[test]
fn an_unreadable_file_is_named_with_its_errno() {
    let mut slots = all_read();
    slots[0] = FirmwareSlot::Unread(-14);
    let (files, lines) = firmware_to_carry(&slots);
    assert_eq!(files.len(), 8);
    assert!(lines[0].starts_with(&format!(
        "[INSTALL] firmware: {} could not be read (errno -14)",
        FIRMWARE_NAMES[0]
    )));
}

#[test]
fn files_never_go_without_their_licence() {
    let mut slots = all_read();
    slots[8] = FirmwareSlot::Absent;
    let (files, lines) = firmware_to_carry(&slots);
    assert!(files.is_empty(), "{:?}", names(&files));
    assert!(lines.last().unwrap().contains("only with its licence"), "{lines:?}");
}

#[test]
fn a_licence_alone_is_not_carried() {
    let mut slots = [FirmwareSlot::Absent; 9];
    slots[8] = FirmwareSlot::Read(DATA);
    let (files, lines) = firmware_to_carry(&slots);
    assert!(files.is_empty());
    assert!(lines.last().unwrap().contains("licence came with no files"), "{lines:?}");
}
