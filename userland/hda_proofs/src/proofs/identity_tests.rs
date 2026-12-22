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
//! Naming the machine's audio when it cannot play.
//! The PCI identities the driver sorts controllers by: the Skylake family
//! whole, and each of the other tests held to its vendor and class.

use crate::controller::intel::{amd_acp, dsp_capable, skl_family};

/// `AZX_DRIVER_SKL` in sound/pci/hda/hda_intel.c (Linux 6.10), in its order.
const LINUX_SKL: [u16; 43] = [
    0xa170, 0x9d70, 0xa171, 0x9d71, 0xa2f0, 0xa348, 0x9dc8, 0x02c8, 0x06c8, 0xf1c8, 0xa3f0, 0xf0c8,
    0x34c8, 0x3dc8, 0x38c8, 0x4dc8, 0xa0c8, 0x43c8, 0x490d, 0x4f90, 0x4f91, 0x4f92, 0x7ad0, 0x51c8,
    0x51c9, 0x51cd, 0x51cc, 0x54c8, 0x4b55, 0x4b58, 0x7a50, 0x51ca, 0x51cb, 0x51ce, 0x51cf, 0x7e28,
    0xe2f7, 0xa828, 0x7f50, 0x7728, 0x5a98, 0x3198, 0x98c8,
];

#[test]
fn every_skylake_family_id_is_one_and_only_from_intel() {
    for id in LINUX_SKL {
        assert!(skl_family(0x8086, id), "{id:#06x} left out");
        assert!(!skl_family(0x1022, id), "{id:#06x} taken from another vendor");
    }
}

#[test]
fn only_intel_marks_a_dsp_by_class_and_only_amd_has_an_acp() {
    assert!(!dsp_capable(0x1022, 0x15e3, 0x01), "an AMD class 0x0401 read as a DSP");
    assert!(amd_acp(0x1022, 0x04, 0x80));
    assert!(!amd_acp(0x8086, 0x04, 0x80), "an Intel 0x0480 read as an ACP");
    assert!(!amd_acp(0x1022, 0x03, 0x80), "a class 0x03 read as an ACP");
}
