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
//! The models drive for the parts of a model, or None, said in one line: the
//! drive holds the model, lacks it, is refused, or failed its checks. No
//! models drive at all is the usual case and says nothing.

use super::{refused, Kernel, ModelDrive};
use crate::stats::note;
use alloc::boxed::Box;
use nonos_libc::{mk_cap_check, mk_getpid};

/// DriveModels, the right to read the models drive (abi/caps.toml).
const DRIVE_MODELS: u64 = 0x0002_0000_0000_0000;

/// ENODEV: the machine has no models drive.
const ENODEV: i64 = 19;

pub fn open_said(files: &[(u64, [u8; 32])]) -> Option<Box<ModelDrive<Kernel>>> {
    // Without DriveModels MkDriveRead is outside this capsule manifest, a
    // kill, not a refusal: a release seal does not grant it. Asked first
    // (MkCapCheck is ungated), and without it the volume path is taken.
    if !mk_cap_check(mk_getpid(), DRIVE_MODELS) {
        return None;
    }
    match ModelDrive::find(Kernel, files) {
        Ok(Some(d)) => {
            note(b"[TIDE] the model is read from the signed models drive\n");
            Some(Box::new(d))
        }
        Ok(None) => {
            note(b"[TIDE] the models drive lacks this model: reading through the volume\n");
            None
        }
        Err(_) if refused() == ENODEV => None,
        Err(e) => {
            let errno = refused();
            note(
                alloc::format!(
                    "[TIDE] the models drive is unused ({e:?}, errno {errno}): reading through the volume\n"
                )
                .as_bytes(),
            );
            None
        }
    }
}
