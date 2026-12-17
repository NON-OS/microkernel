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
//! What `nonos dev build` writes into out/: the tag of this machine over the
//! program it built (MkLocalSign), and the files themselves, out/ made first.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_dev::{layout, NO_LOCAL_SIGN};

use nonos_libc::{mk_cap_check, mk_getpid, mk_local_sign, mk_local_sign_len};

/// LocalSign, as abi/caps.toml numbers it.
const LOCAL_SIGN: u64 = 1 << 33;

/// The tag of this machine over `elf` holding `caps`, or the errno refusing it.
pub(super) fn tag(elf: &[u8], caps: u64) -> Result<Vec<u8>, i64> {
    // A release seal leaves LocalSign out of the manifest, and a call outside
    // it ends the capsule: asked first.
    if !mk_cap_check(mk_getpid(), LOCAL_SIGN) {
        return Err(NO_LOCAL_SIGN);
    }
    let len = mk_local_sign_len(elf, caps);
    if len < 0 {
        return Err(len);
    }
    let mut buf = alloc::vec![0u8; len as usize];
    let wrote = mk_local_sign(elf, caps, &mut buf);
    if wrote < 0 {
        return Err(wrote);
    }
    buf.truncate(wrote as usize);
    Ok(buf)
}

/// Each (path below the folder of the app, bytes) written under `dir`, out/
/// made first; the line saying which could not be.
pub(super) fn write(
    owner: u32,
    dir: &[u8],
    name: &str,
    files: &[(String, &[u8])],
) -> Result<(), String> {
    let out_dir = [dir, b"/", layout::OUT.as_bytes()].concat();
    if vfs::stat(owner, &out_dir).is_err() && vfs::mkdir(owner, &out_dir).is_err() {
        return Err(alloc::format!("{name}/{} cannot be made", layout::OUT));
    }
    for (rel, bytes) in files {
        let at = [dir, b"/", rel.as_bytes()].concat();
        vfs::write_file(owner, &at, bytes).map_err(|why| alloc::format!("{name}/{rel}: {why}"))?;
    }
    Ok(())
}
