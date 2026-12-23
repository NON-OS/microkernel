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

//! The copy form check of spawn_proof (capsule_spawn_proof/src/
//! copy_verdict.rs): EACCES read from the raw OS error std gives for -13,
//! never EPERM, and each line naming the case it is about.

use crate::copy_verdict::{exact, flipped, is_eacces, EACCES};
use std::io::{Error, ErrorKind::PermissionDenied};
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

/// What std gives for the errno `MkProcSpawn` answered (`calls.rs`).
fn refused(errno: i32) -> Error {
    Error::from_raw_os_error(errno)
}

#[test]
fn the_raw_errno_13_alone_reads_as_eacces() {
    assert_eq!(EACCES, 13);
    assert!(is_eacces(&refused(13)));
    for errno in [1, 2, 8, 22, 95, 4] {
        assert!(!is_eacces(&refused(errno)), "{errno}");
    }
    assert_eq!(refused(1).kind(), refused(13).kind(), "EPERM is PermissionDenied too");
    assert!(!is_eacces(&Error::new(PermissionDenied, "not admitted on this boot")));
}

#[test]
fn a_flipped_copy_refused_eacces_passes_and_says_the_exact_copy_ran() {
    let ok = flipped(139640, Err(refused(13)));
    assert_eq!(
        ok.as_deref(),
        Ok("the exact copy ran; the copy with byte 139640 flipped was refused EACCES")
    );
    let eperm = flipped(7, Err(refused(1))).unwrap_err();
    assert!(eperm.starts_with(
        "the exact copy ran; the copy with byte 7 flipped was refused, but not EACCES"
    ));
    let ran = flipped(7, Ok(ExitStatus::from_raw(0))).unwrap_err();
    assert!(ran.contains("byte 7 flipped ran"), "{ran}");
}

#[test]
fn the_exact_copy_is_named_when_it_fails_and_the_flipped_one_is_not_tried() {
    assert_eq!(exact(Ok(ExitStatus::from_raw(0))), Ok(()));
    let refused = exact(Err(refused(13))).unwrap_err();
    assert!(refused.starts_with("the exact copy was refused") && refused.ends_with("not tried"));
    let exited = exact(Ok(ExitStatus::from_raw(1 << 8))).unwrap_err();
    assert!(exited.starts_with("the exact copy exited") && exited.ends_with("not tried"));
}
