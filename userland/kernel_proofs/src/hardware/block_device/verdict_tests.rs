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

//! The boot disk verdict and what follows from it
//! (src/hardware/block_device/verdict.rs): only a head read whole and
//! found to differ fails the disk, a failed disk is handed to nobody, and
//! the copy answers or is set aside by the verdict alone.

use super::head_verdict::Head;
use super::verdict::{copy_first, set_aside_of, usable_of, verdict_of, Verdict};
use super::BlockDeviceError as E;

const ALL: [Verdict; 4] = [Verdict::Agrees, Verdict::Failed, Verdict::Foreign, Verdict::Unchecked];

#[test]
fn only_a_head_read_whole_that_differs_fails_the_disk() {
    let never = || -> Head<E> { panic!("compared a disk whose copy is not its own") };
    assert_eq!(verdict_of(false, true, true, never), Ok(Verdict::Foreign));
    assert_eq!(verdict_of(false, false, false, never), Ok(Verdict::Unchecked));
    assert_eq!(verdict_of(true, true, false, never), Ok(Verdict::Failed), "no room for the store");
    assert_eq!(verdict_of(true, true, true, || Head::Agrees), Ok(Verdict::Agrees));
    assert_eq!(verdict_of(true, true, true, || Head::Differs), Ok(Verdict::Failed));
    for e in [E::NotReady, E::DeviceFailure, E::TransportFailure, E::AccessDenied] {
        assert_eq!(verdict_of(true, true, true, || Head::ReadFailed(e)), Err(e), "{e:?}");
    }
    assert_eq!(verdict_of(true, true, true, || Head::NoRoom), Err(E::DeviceFailure));
    assert_eq!(
        verdict_of(true, true, true, || Head::Unsteady),
        Err(E::DeviceFailure),
        "kept nothing"
    );
}

#[test]
fn a_failed_disk_is_handed_to_nobody() {
    assert_eq!(usable_of::<u8>(None), Ok(None));
    for v in ALL {
        let want = if v == Verdict::Failed { Err(E::DeviceFailure) } else { Ok(Some(3)) };
        assert_eq!(usable_of(Some((3u8, v))), want, "{v:?}");
    }
}

#[test]
fn the_copy_answers_or_is_set_aside_by_the_verdict_alone() {
    for (b_named, own) in [(false, false), (false, true), (true, false), (true, true)] {
        for v in ALL {
            assert_eq!(set_aside_of(Some(v), b_named, own), v == Verdict::Foreign, "{v:?}");
        }
        assert_eq!(set_aside_of(None, b_named, own), b_named && !own, "{b_named} {own}");
    }
}

#[test]
fn a_failed_disk_is_never_read_past_the_copy() {
    for kept in [None, Some(false), Some(true)] {
        assert!(copy_first(Some(Verdict::Failed), kept), "{kept:?}");
    }
    assert!(copy_first(None, None), "nothing kept");
    for v in [Verdict::Agrees, Verdict::Foreign, Verdict::Unchecked] {
        assert!(copy_first(Some(v), Some(true)));
        assert!(!copy_first(Some(v), Some(false)), "{v:?}: a disk that answers itself");
    }
}
