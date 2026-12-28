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
//! A confinement line names the unit that confines: AMD-Vi on a machine
//! whose IVRS the kernel took, where the first matrix run read VT-d on every
//! claim and release; VT-d on an Intel machine and on one with no unit.

use super::say_rule::tag;
use crate::memory::iommu::IommuVendor;

#[test]
fn the_tag_is_the_unit_in_service() {
    assert_eq!(tag(IommuVendor::AmdVi), b"[AMD-VI] ");
    assert_eq!(tag(IommuVendor::IntelVtd), b"[VT-D] ");
    assert_eq!(tag(IommuVendor::Absent), b"[VT-D] ", "the lines a judge reads with no unit");
}

#[test]
fn every_confinement_line_carries_the_tag() {
    let src = include_str!("../../../../src/hardware/broker/confine/say.rs");
    assert!(src
        .contains("let tag = super::say_rule::tag(crate::memory::iommu::capabilities().vendor);"));
    assert!(src.contains("l.str(tag).str(what).end();"));
    assert!(!src.contains("b\"[VT-D] \""), "no fixed tag left");
}
