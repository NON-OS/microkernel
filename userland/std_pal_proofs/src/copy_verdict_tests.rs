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
//! copy_verdict.rs): EACCES read from the kind and the line std gives for
//! -13, and each line naming the case it is about.

use crate::copy_verdict::{exact, flipped, is_eacces, EACCES_LINE};
use crate::sys::process::refusal::reason;
use std::io::{Error, ErrorKind::PermissionDenied};
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

#[test]
fn the_line_std_gives_for_minus_13_alone_reads_as_eacces() {
    assert!(reason(-13).contains(EACCES_LINE));
    for rc in [-1, -2, -8, -22, -95, -4] {
        assert!(!reason(rc).contains(EACCES_LINE), "{rc}: {}", reason(rc));
    }
    assert!(is_eacces(&Error::new(PermissionDenied, reason(-13))));
    assert!(!is_eacces(&Error::new(PermissionDenied, reason(-1))), "EPERM");
}

#[test]
fn a_flipped_copy_refused_eacces_passes_and_says_the_exact_copy_ran() {
    let ok = flipped(139640, Err(Error::new(PermissionDenied, reason(-13))));
    assert_eq!(
        ok.as_deref(),
        Ok("the exact copy ran; the copy with byte 139640 flipped was refused EACCES")
    );
    let eperm = flipped(7, Err(Error::new(PermissionDenied, reason(-1)))).unwrap_err();
    assert!(eperm.starts_with(
        "the exact copy ran; the copy with byte 7 flipped was refused, but not EACCES"
    ));
    let ran = flipped(7, Ok(ExitStatus::from_raw(0))).unwrap_err();
    assert!(ran.contains("byte 7 flipped ran"), "{ran}");
}

#[test]
fn the_exact_copy_is_named_when_it_fails_and_the_flipped_one_is_not_tried() {
    assert_eq!(exact(Ok(ExitStatus::from_raw(0))), Ok(()));
    let refused = exact(Err(Error::new(PermissionDenied, reason(-13)))).unwrap_err();
    assert!(refused.starts_with("the exact copy was refused") && refused.ends_with("not tried"));
    let exited = exact(Ok(ExitStatus::from_raw(1 << 8))).unwrap_err();
    assert!(exited.starts_with("the exact copy exited") && exited.ends_with("not tried"));
}
