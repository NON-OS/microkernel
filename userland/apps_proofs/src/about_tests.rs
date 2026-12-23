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

//! About shows what the kernel holds, not what the build declared: the
//! admission of this window is a pass only when the registry records a proved
//! admission for this window, the capability count is taken from the word
//! the kernel recorded, and the System section names the path the
//! compositor actually presents through.

use crate::about_data::admission::{badge, of, under, Admission};
use crate::about_data::caps::{granted, ADMIN, ALL_CAPS, ATTEST_READ, DEBUG, MASK};
use crate::about_data::own_caps::declared;
use crate::about_data::present::path;

const ME: u32 = 41;

#[test]
fn a_window_admitted_under_a_proof_is_verified() {
    let registry = [(7, 0), (ME, 0), (52, 255)];
    assert_eq!(of(ME, Some(&registry)), Admission::Proved);
    let enrolled = [(ME, 3)];
    assert_eq!(of(ME, Some(&enrolled)), Admission::Enrolled);
    assert!(!badge(Admission::Enrolled).1, "a person let it in, no release holds it");
    let (label, pass, _) = badge(Admission::Proved);
    assert_eq!((label, pass), (&b"Verified"[..], true));
}

#[test]
fn an_admission_by_a_kernel_that_is_not_proven_is_no_pass() {
    use Admission::{Missing, Proved, SignedOnly, Unbacked, Unread};
    assert_eq!((under(Proved, true), under(Proved, false)), (Proved, Unbacked));
    assert!(!badge(Unbacked).1);
    for a in [SignedOnly, Missing, Unread] {
        assert_eq!((under(a, true), under(a, false)), (a, a));
    }
}

#[test]
fn a_window_admitted_on_a_signature_alone_is_not_drawn_as_a_pass() {
    let registry = [(ME, 255)];
    assert_eq!(of(ME, Some(&registry)), Admission::SignedOnly);
    assert!(!badge(Admission::SignedOnly).1);
}

#[test]
fn a_window_the_registry_does_not_list_is_not_admitted() {
    let registry = [(7, 0), (52, 255)];
    assert_eq!(of(ME, Some(&registry)), Admission::Missing);
    let (label, pass, _) = badge(Admission::Missing);
    assert_eq!(label, b"Not admitted");
    assert!(!pass);
}

#[test]
fn a_registry_that_was_not_read_is_unknown_never_verified() {
    assert_eq!(of(ME, None), Admission::Unread);
    assert_eq!(of(0, Some(&[(0, 0)])), Admission::Unread);
    let (label, pass, _) = badge(Admission::Unread);
    assert_eq!(label, b"Unknown");
    assert!(!pass);
}

#[test]
fn the_capability_count_follows_the_word_it_is_given() {
    assert_eq!(granted(MASK), 6);
    assert_eq!(granted(MASK & !ATTEST_READ), 5);
    assert_eq!(granted(MASK | DEBUG), 7);
    assert_eq!(granted(0), 0);
    assert_eq!(granted(u64::MAX), ALL_CAPS.len() as u64);
}

#[test]
fn the_window_holds_what_its_manifest_declares_with_or_without_debug() {
    assert!(declared(MASK) && declared(MASK | DEBUG));
    assert!(!declared(MASK | ADMIN) && !declared(MASK & !ATTEST_READ) && !declared(0));
}

#[test]
fn the_present_path_names_virtio_only_when_the_driver_announced() {
    assert_eq!(path(Some("driver.virtio_gpu0")), b"compositor + driver.virtio_gpu");
    assert_eq!(path(Some("driver.bga0")), b"compositor + driver.bga");
    assert_eq!(path(Some("driver.other0")), b"compositor + display driver");
    assert_eq!(path(None), b"compositor + firmware framebuffer");
}
