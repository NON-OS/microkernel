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

//! Which kernel trailers the loader checks (kernel_verify/proof.rs): a
//! release loader takes a kernel only on a STARK, never on a path alone.

use crate::kernel_verify::KernelProof;

const FORMS: [(bool, bool); 3] = [(true, false), (false, true), (false, false)];

#[test]
fn a_release_loader_takes_no_kernel_on_a_path_alone() {
    for (native, v4) in FORMS {
        if KernelProof::checks(native, v4, false) {
            assert_eq!(
                KernelProof::verified(native),
                KernelProof::Stark,
                "native {native} v4 {v4}"
            );
        }
    }
}

#[test]
fn a_release_loader_refuses_a_native_path_trailer() {
    assert!(!KernelProof::checks(true, false, false));
}

#[test]
fn every_loader_checks_a_stark_trailer() {
    for dev in [false, true] {
        assert!(KernelProof::checks(false, true, dev));
        assert_eq!(KernelProof::verified(false), KernelProof::Stark);
    }
}

#[test]
fn an_unknown_trailer_is_checked_by_no_loader() {
    for dev in [false, true] {
        assert!(!KernelProof::checks(false, false, dev));
    }
}

#[test]
fn a_development_loader_takes_a_native_path_as_path_only() {
    assert!(KernelProof::checks(true, false, true));
    assert_eq!(KernelProof::verified(true), KernelProof::PathOnly);
}
