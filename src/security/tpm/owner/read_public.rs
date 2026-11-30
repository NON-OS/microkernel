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

//! `TPM2_NV_ReadPublic`: an index's public area and the name the TPM
//! computed for it, or that no index is defined there. TPM 2.0 Part 3, 31.6.

use alloc::vec::Vec;

use crate::security::tpm::ak::cursor::Cursor;
use crate::security::tpm::enroll::nv_public::build_nv_read_public;
use crate::security::tpm::machine_key::consts::HEADER_LEN;
use crate::security::tpm::machine_key::run::run;
use crate::security::tpm::machine_key::wire::checked;
use crate::security::tpm::machine_key::KeyError;

/// An index's public area and name.
pub(super) struct NvPublic {
    pub public: Vec<u8>,
    pub name: Vec<u8>,
}

/// TPM_RC_HANDLE in format one, at any handle position: no such index.
fn no_such_index(rc: u32) -> bool {
    rc & 0x80 != 0 && rc & 0x3F == 0x0B
}

/// What the TPM holds at `index`; `None` when nothing is defined there.
pub(super) fn read_public(index: u32) -> Result<Option<NvPublic>, KeyError> {
    let resp = run(&build_nv_read_public(index))?;
    let r = match checked(&resp) {
        Err(KeyError::Refused(rc)) if no_such_index(rc) => return Ok(None),
        other => other?,
    };
    let mut c = Cursor::at(r, HEADER_LEN);
    let n = c.u16()? as usize;
    let public = c.take(n)?.to_vec();
    let m = c.u16()? as usize;
    let name = c.take(m)?.to_vec();
    Ok(Some(NvPublic { public, name }))
}
