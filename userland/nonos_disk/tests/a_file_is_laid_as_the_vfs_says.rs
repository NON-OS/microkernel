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

//! Which files an installer takes as the image laid them (LaidFolders): the
//! names the file service gives for their folder, asked once a folder; a
//! folder it would not answer for lays nothing, and the reason is kept for
//! the installer, which then writes nothing.

use std::cell::RefCell;

use nonos_disk::LaidFolders;

#[test]
fn a_file_is_laid_when_its_folder_names_it_as_kept() {
    let asked = RefCell::new(Vec::new());
    let ask = |dir: &str| {
        asked.borrow_mut().push(dir.to_string());
        Ok(vec!["passwd".to_string(), "group".to_string()])
    };
    let mut laid = LaidFolders::new();
    assert!(laid.as_laid("/linux/etc/passwd", ask));
    assert!(laid.as_laid("/linux/etc/group", ask));
    assert!(!laid.as_laid("/linux/etc/shadow", ask), "a name the folder does not keep");
    assert!(!laid.as_laid("/linux/etc/pass", ask), "the whole name, not a prefix");
    assert_eq!(*asked.borrow(), vec!["/linux/etc".to_string()], "a folder is asked once");
    assert_eq!(laid.refused(), None);
    assert!(!laid.as_laid("passwd", ask), "a path with no folder");
}

#[test]
fn a_folder_the_service_refuses_lays_nothing_and_keeps_the_reason() {
    let mut laid = LaidFolders::new();
    let refuse = |_: &str| Err("the vfs did not answer".to_string());
    assert!(!laid.as_laid("/linux/usr/lib/python312.zip", refuse));
    assert!(
        !laid.as_laid("/linux/usr/lib/other", |_: &str| Ok(vec!["other".to_string()])),
        "the refused folder is not asked again"
    );
    assert!(!laid.as_laid("/linux/etc/x", |_: &str| Err("later".to_string())));
    assert_eq!(laid.refused(), Some("the vfs did not answer"), "the first reason is kept");
    assert!(
        laid.as_laid("/linux/bin/sh", |_: &str| Ok(vec!["sh".to_string()])),
        "a folder it answers for still lays its files"
    );
}
