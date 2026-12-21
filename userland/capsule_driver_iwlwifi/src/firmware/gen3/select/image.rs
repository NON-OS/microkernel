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

//! The gen3 firmware images this driver carries, one per adapter family
//! and radio it can run.

/// A gen3 firmware image; the status detail carries its number.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Image {
    /// iwlwifi-so-a0-gf-a0-86.ucode (AX211), 6 GHz capable.
    SoGf,
    /// iwlwifi-so-a0-hr-b0-84.ucode (AX201 module on an SO platform).
    SoHr,
    /// iwlwifi-ty-a0-gf-a0-86.ucode (the discrete AX210).
    TyGf,
    /// iwlwifi-ma-b0-gf-a0-86.ucode (Meteor Lake with a GF radio).
    MaGf,
    /// iwlwifi-gl-c0-fm-c0-92.ucode (BE200).
    GlFm,
    /// iwlwifi-bz-b0-fm-c0-92.ucode (BE201).
    BzFm,
    /// iwlwifi-ma-b0-gf4-a0-86.ucode (Meteor Lake with a dual-radio GF4).
    MaGf4,
    /// iwlwifi-Qu-b0-hr-b0-77.ucode, -Qu-c0-hr-b0-77, -QuZ-a0-hr-b0-77 (the
    /// AX201 CNVi of Ice, Comet, Tiger and Jasper Lake) and -cc-a0-77 (AX200).
    QuB0Hr,
    QuC0Hr,
    QuZHr,
    CcHr,
}
