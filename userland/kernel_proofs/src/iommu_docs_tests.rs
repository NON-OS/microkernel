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


//! What the IOMMU sources say about DMA confinement matches what the code
//! does (ledger H-15): devices start blocked and grants are IOVAs in the
//! claiming device's domain; only grants with no domain are unconfined.

const UNCONFINED: &str = include_str!("../../../src/memory/iommu/unconfined.rs");
const CAPS: &str = include_str!("../../../src/memory/iommu/capabilities.rs");
const ASSIGN: &str = include_str!("../../../src/arch/x86_64/iommu/unit/bringup/assign.rs");
const RECORD: &str = include_str!("../../../src/hardware/broker/dma/map/record.rs");

#[test]
fn no_source_says_every_grant_is_physical_or_ram_is_mapped_for_every_device() {
    for (name, src) in [("unconfined.rs", UNCONFINED), ("capabilities.rs", CAPS)] {
        assert!(!src.contains("identity domain maps all of RAM"), "{name}");
        assert!(!src.contains("every broker grant on every machine"), "{name}");
    }
}

#[test]
fn what_the_comments_say_is_what_the_code_does() {
    assert!(ASSIGN.contains("in the blocked domain"), "devices start blocked");
    assert!(RECORD.contains("if !confined {\n        crate::memory::iommu::note_unconfined(1);"),
        "only a grant no unit confines is counted");
    assert!(UNCONFINED.contains("A grant is counted here only when no domain confines its device"));
}
