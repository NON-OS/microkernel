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

//! A program of the packages drive (/pkg), proved by the kernel itself
//! (MkDriveProof): it reads the file through the drive it kept at boot,
//! every chunk checked, and admits only when the image this loader holds is
//! that file, recording the proof of the file digest as the exec measurement.
//! Nothing here compares or grants: a drive file is admitted holding
//! nothing, as a local proof admits one.

use nonos_libc::{mk_drive_proof, CapsuleVerifySummary};
use nonos_linux_policy::vouch::in_a_domain;

/// `path` is that of the guest, under /pkg; the drive names it from its root.
pub fn verify(path: &[u8], image: &[u8]) -> Result<CapsuleVerifySummary, &'static str> {
    if in_a_domain(image) {
        return Err("a policy is not a program");
    }
    let on_drive = path.strip_prefix(b"/pkg/").ok_or("not a file of the packages drive")?;
    let mut out = [0u8; 56];
    if mk_drive_proof(on_drive, image, &mut out) != 0 {
        return Err("the kernel did not prove this program a file of the packages drive");
    }
    Ok(CapsuleVerifySummary::zeroed())
}
