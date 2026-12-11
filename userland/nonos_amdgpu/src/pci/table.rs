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

use super::family::Family;

/// The PCI vendor of AMD id those of (ATI, kept by AMD).
pub const VENDOR_AMD: u16 = 0x1002;

/// The discrete device ids the driver takes. Only ids found in public AMD
/// or Linux sources are listed; any other id is refused, not guessed at.
///
/// RDNA2: The pciidlist of Linux amdgpu, drivers/gpu/drm/amd/amdgpu/amdgpu_drv.c,
/// the CHIP_SIENNA_CICHLID, CHIP_NAVY_FLOUNDER, CHIP_DIMGREY_CAVEFISH and
/// CHIP_BEIGE_GOBY entries.
///
/// RDNA3: Linux binds these by class and IP discovery, not by id, so they
/// are not in pciidlist; the ids are from libdrm data/amdgpu.ids, the
/// marketing-name table AMD maintains for its user-space driver.
pub const DISCRETE: &[(u16, Family)] = &[
    (0x73A0, Family::Navi21),
    (0x73A1, Family::Navi21),
    (0x73A2, Family::Navi21),
    (0x73A3, Family::Navi21),
    (0x73A5, Family::Navi21),
    (0x73A8, Family::Navi21),
    (0x73A9, Family::Navi21),
    (0x73AB, Family::Navi21),
    (0x73AC, Family::Navi21),
    (0x73AD, Family::Navi21),
    (0x73AE, Family::Navi21),
    (0x73AF, Family::Navi21),
    (0x73BF, Family::Navi21),
    (0x73C0, Family::Navi22),
    (0x73C1, Family::Navi22),
    (0x73C3, Family::Navi22),
    (0x73DA, Family::Navi22),
    (0x73DB, Family::Navi22),
    (0x73DC, Family::Navi22),
    (0x73DD, Family::Navi22),
    (0x73DE, Family::Navi22),
    (0x73DF, Family::Navi22),
    (0x73E0, Family::Navi23),
    (0x73E1, Family::Navi23),
    (0x73E2, Family::Navi23),
    (0x73E3, Family::Navi23),
    (0x73E8, Family::Navi23),
    (0x73E9, Family::Navi23),
    (0x73EA, Family::Navi23),
    (0x73EB, Family::Navi23),
    (0x73EC, Family::Navi23),
    (0x73ED, Family::Navi23),
    (0x73EF, Family::Navi23),
    (0x73FF, Family::Navi23),
    (0x7420, Family::Navi24),
    (0x7421, Family::Navi24),
    (0x7422, Family::Navi24),
    (0x7423, Family::Navi24),
    (0x7424, Family::Navi24),
    (0x743F, Family::Navi24),
    (0x7448, Family::Navi31),
    (0x744C, Family::Navi31),
    (0x745E, Family::Navi31),
    (0x747E, Family::Navi32),
    (0x7480, Family::Navi33),
    (0x7483, Family::Navi33),
];

/// RDNA2 integrated parts in the same pciidlist (CHIP_VANGOGH and
/// CHIP_YELLOW_CARP, both flagged AMD_IS_APU). They are known, and refused
/// by name: they have no VRAM of their own for this driver to manage.
pub const INTEGRATED: &[(u16, &str)] = &[
    (0x163F, "van_gogh"),
    (0x164D, "yellow_carp"),
    (0x1681, "yellow_carp"),
];
