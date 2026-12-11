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

//! The TPM maker and firmware (MkTpmVendor). A machine with no TPM has no
//! line, which is what it has; any other refusal is the errno of the kernel.

use nonos_hwreport::tpm::Tpm;
use nonos_libc::{mk_tpm_vendor, TPM_VENDOR_LEN};

const ENODEV: i64 = -19;

pub fn tpm() -> Result<Option<Tpm>, i64> {
    let mut b = [0u8; TPM_VENDOR_LEN];
    let rc = mk_tpm_vendor(&mut b);
    if rc == ENODEV {
        return Ok(None);
    }
    if rc != TPM_VENDOR_LEN as i64 {
        return Err(if rc < 0 { rc } else { -5 });
    }
    let mut w = [0u32; 8];
    for (word, chunk) in w.iter_mut().zip(b.chunks_exact(4)) {
        *word = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    Ok(Some(Tpm::from_words(w)))
}
