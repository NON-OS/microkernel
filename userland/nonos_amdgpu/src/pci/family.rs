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

/// The RDNA generation a family belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rdna {
    Two,
    Three,
}

/// One discrete silicon family. The names are the dies' public names; the
/// graphics IP versions are the ones the IP discovery of Linux amdgpu reports
/// for them (amdgpu_discovery.c) and names their firmware after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Navi21,
    Navi22,
    Navi23,
    Navi24,
    Navi31,
    Navi32,
    Navi33,
}

impl Family {
    pub const ALL: [Family; 7] = [
        Family::Navi21,
        Family::Navi22,
        Family::Navi23,
        Family::Navi24,
        Family::Navi31,
        Family::Navi32,
        Family::Navi33,
    ];

    pub const fn rdna(self) -> Rdna {
        match self {
            Family::Navi21 | Family::Navi22 | Family::Navi23 | Family::Navi24 => Rdna::Two,
            Family::Navi31 | Family::Navi32 | Family::Navi33 => Rdna::Three,
        }
    }

    /// The GC (graphics and compute) IP version as (major, minor, revision).
    pub const fn gc_version(self) -> (u8, u8, u8) {
        match self {
            Family::Navi21 => (10, 3, 0),
            Family::Navi22 => (10, 3, 2),
            Family::Navi23 => (10, 3, 4),
            Family::Navi24 => (10, 3, 5),
            Family::Navi31 => (11, 0, 0),
            Family::Navi32 => (11, 0, 3),
            Family::Navi33 => (11, 0, 2),
        }
    }

    /// The name Linux amdgpu gives the family: its chip codename for
    /// RDNA2 (CHIP_SIENNA_CICHLID and so on, amdgpu_drv.c), and for RDNA3,
    /// which Linux identifies by IP version alone, the GC IP name.
    pub const fn linux_name(self) -> &'static str {
        match self {
            Family::Navi21 => "sienna_cichlid",
            Family::Navi22 => "navy_flounder",
            Family::Navi23 => "dimgrey_cavefish",
            Family::Navi24 => "beige_goby",
            Family::Navi31 => "gc_11_0_0",
            Family::Navi32 => "gc_11_0_3",
            Family::Navi33 => "gc_11_0_2",
        }
    }
}
