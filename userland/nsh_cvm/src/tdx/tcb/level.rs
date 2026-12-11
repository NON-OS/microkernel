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

//! The TCB level of one platform and TDX module (Intel QVL TCB evaluation
//! for TDX): the first platform level whose SGX components, PCE SVN and TDX
//! components the platform meets, the TDX components from the third when the
//! module major version, `TEE_TCB_SVN[1]`, is not 0; and, for such a module,
//! the first level of its `TDX_<major>` identity that `TEE_TCB_SVN[0]`
//! meets. The grade is the worse of the two; a TCB that meets no level,
//! or a module without its identity, is `Unaccepted`.

use super::doc::{Module, TcbInfo};
use crate::tdx::pck::SgxTcb;
use crate::tdx::policy::TcbGrade;

/// Whether each byte of `have` from `from` on is at least that of `need`.
fn meets(have: &[u8; 16], need: &[u8; 16], from: usize) -> bool {
    have.iter().zip(need).skip(from).all(|(h, n)| h >= n)
}

/// Whether the SEAM signer and attributes of the TD report match `m`.
fn signed(m: &Module, seam: &([u8; 48], [u8; 8])) -> bool {
    let masked = seam.1.iter().zip(&m.mask).map(|(a, k)| a & k);
    m.mrsigner == seam.0 && masked.eq(m.attributes.iter().copied())
}

/// The grade of the platform TCB `pck` and the module TCB `tee_tcb_svn`,
/// with the SEAM signer and attributes `seam`, under `info`.
pub fn grade(
    info: &TcbInfo,
    pck: &SgxTcb,
    tee_tcb_svn: &[u8; 16],
    seam: &([u8; 48], [u8; 8]),
) -> TcbGrade {
    let major = tee_tcb_svn[1];
    let skip = if major > 0 { 2 } else { 0 };
    let platform = info.levels.iter().find(|l| {
        meets(&pck.components, &l.sgx, 0)
            && pck.pce_svn >= l.pce
            && meets(tee_tcb_svn, &l.tdx, skip)
    });
    let Some(platform) = platform.map(|l| l.grade) else { return TcbGrade::Unaccepted };
    if major == 0 {
        return if signed(&info.module, seam) { platform } else { TcbGrade::Unaccepted };
    }
    let module = info.identities.iter().find(|m| m.version == major && signed(m, seam));
    let level = module.and_then(|m| m.levels.iter().find(|(isvsvn, _)| tee_tcb_svn[0] >= *isvsvn));
    level.map_or(TcbGrade::Unaccepted, |(_, g)| platform.max(*g))
}
