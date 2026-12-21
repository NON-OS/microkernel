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

//! The installer calls of the ADR 0004 stage tests. In the first release
//! the installer alone stages an image in frames, for the sender it serves
//! (`MkCapsuleLoad` of a SpawnBroker holder), so every staged load these
//! tests make is an `OP_LOAD_BY_NAME`, charged to the account and the class
//! of this capsule, the open class.
//!
//! Two test capsules are loaded, which the store of the stage lane alone
//! carries (mk/43-store-stage.mk): `stage_pad`, an image of 4 096 pages
//! (16 MiB, the open bound), and `stage_page`, one that fits a page
//! (userland/capsule_stage_pad, capsule_stage_page). Both need no more than
//! CoreExec, IPC and Memory and exit at once. A store without them answers EINVAL,
//! and each test then says so in a note and tries nothing.

use nonos_libc::ipc_call;
use nonos_libc::slice::service::service_lookup_into;

pub const PAD: &[u8] = b"stage_pad";
pub const PAGE: &[u8] = b"stage_page";
/// The frames of one run of `stage_pad`.
pub const PAD_FRAMES: u64 = 4_096;

pub const EPERM: i64 = -1;
pub const EAGAIN: i64 = -11;
pub const EINVAL: i64 = -22;
pub const ETIMEDOUT: i64 = -110;
/// A reply shorter than the header and the pid it must carry.
pub const ESHORT: i64 = -71;

/// OP_LOAD_BY_NAME and OP_LIST_INSTALLED (capsule_installer protocol/types.rs).
const OP_LOAD_BY_NAME: u16 = 4;
const OP_LIST_INSTALLED: u16 = 5;
const HDR: usize = 8;
/// The longest name the installer takes, and the arguments sent at most.
const NAME_MAX: usize = 64;
const ARGS_MAX: usize = 16;

/// The port of the installer, or None in an image without one.
pub fn installer() -> Option<u64> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(b"installer", Some(&mut port), Some(&mut pid));
    (rc >= 0 && port != 0).then_some(u64::from(port))
}

/// One load of `name` with `args`, waited for at most `wait_ms`: the pid of
/// the child, or the errno the installer, the kernel or the call gave.
pub fn load(port: u64, name: &[u8], args: &[u8], wait_ms: u64) -> i64 {
    if name.len() > NAME_MAX || args.len() > ARGS_MAX {
        return EINVAL;
    }
    // seq(4) | op(2) | 0(2) | requested_caps(8), 0 for the manifest set |
    // name_len(1) | name | args (load_by_name.rs).
    let mut req = [0u8; HDR + 9 + NAME_MAX + ARGS_MAX];
    req[..4].copy_from_slice(&1u32.to_le_bytes());
    req[4..6].copy_from_slice(&OP_LOAD_BY_NAME.to_le_bytes());
    req[HDR + 8] = name.len() as u8;
    let name_end = HDR + 9 + name.len();
    req[HDR + 9..name_end].copy_from_slice(name);
    let end = name_end + args.len();
    req[name_end..end].copy_from_slice(args);
    let mut back = [0u8; 32];
    let rc = ipc_call(port, &req[..end], &mut back, wait_ms);
    if rc < 0 {
        return rc;
    }
    if (rc as usize) < HDR {
        return ESHORT;
    }
    let status = i32::from_le_bytes([back[4], back[5], back[6], back[7]]);
    if status != 0 {
        return i64::from(status);
    }
    if (rc as usize) < HDR + 4 {
        return ESHORT;
    }
    i64::from(u32::from_le_bytes([back[8], back[9], back[10], back[11]]))
}

/// One OP_LIST_INSTALLED, waited for at most `wait_ms`: the bytes of the
/// answer, or the errno of the call. It needs no right of its sender.
pub fn list(port: u64, wait_ms: u64) -> i64 {
    let mut req = [0u8; HDR];
    req[..4].copy_from_slice(&1u32.to_le_bytes());
    req[4..6].copy_from_slice(&OP_LIST_INSTALLED.to_le_bytes());
    let mut back = [0u8; 1024];
    ipc_call(port, &req, &mut back, wait_ms)
}

/// Whether this boot is the lane of the stage tests: its store carries
/// `stage_page` and the installer loads it for this capsule. The kill tests
/// that make no load run only there, so the other lanes keep their time.
pub fn stage_lane() -> bool {
    installer().is_some_and(|port| load(port, PAGE, b"", 5_000) > 0)
}

/// Whether an answer of `load` shows the installer read the files and the
/// kernel weighed the load: a child, or a refusal other than the budget of
/// the installer (EAGAIN), a missing file (EINVAL) or no answer at all.
pub fn admitted(rc: i64) -> bool {
    rc > 0 || !matches!(rc, 0 | EAGAIN | EINVAL | ETIMEDOUT | ESHORT)
}
