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

// NONOS pal local spawn: what Command needs to start a program this machine
// built (cargo's build scripts and test binaries), which carries no
// certificate. A caller holding LocalSign vouches for it with MkLocalSign
// over the ELF and the local ceiling cut to its own caps; the kernel starts
// it in MkProcSpawn's local form, held to a file root.

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

const N_MK_LOCAL_SIGN: i64 = tag4(b"MLSG");
const N_MK_GETPID: i64 = tag4(b"MGPD");
const N_MK_CAP_CHECK: i64 = tag4(b"MCCK");
const N_MK_FILE_ROOT: i64 = tag4(b"MFRT");
/// Capability::IPC, which MkFileRoot needs (abi/syscalls.toml desc.MFRT).
pub const IPC: u64 = 1 << 3;
/// Capability::LocalSign: this process may vouch for what this machine built.
pub const LOCAL_SIGN: u64 = 1 << 33;
/// The most a program this machine built may hold (the kernel's
/// security::local_build::rules::LOCAL_CEILING): CoreExec, IPC, Memory and
/// FileSystem, the last held to its file root.
const LOCAL_CEILING: u64 = (1 << 0) | (1 << 3) | (1 << 4) | (1 << 6);
/// The variable that names a local build's file root, when its working
/// directory is not (a cargo workspace, whose target/ sits above a package).
pub const FILE_ROOT_VAR: &str = "NONOS_FILE_ROOT";

fn trap(n: i64, a: u64, b: u64, c: u64, d: u64, e: u64) -> i64 {
    // SAFETY: MGPD and MCCK take only integers; MFRT is asked with an empty
    // buffer, so writes nothing; MLSG reads (a, b) and writes at most e
    // bytes at d, both buffers its caller owns for the call.
    unsafe { super::trap::trap(n, a, b, c, d, e, 0) }
}

/// Whether this process holds every bit of `mask`.
pub fn holds(mask: u64) -> bool {
    let pid = trap(N_MK_GETPID, 0, 0, 0, 0, 0);
    pid > 0 && trap(N_MK_CAP_CHECK, pid as u64, mask, 0, 0, 0) == 1
}

/// MkFileRoot of this process with an empty buffer: 0 not rooted, ERANGE
/// rooted, else the errno of the call (nonos/form.rs reads it).
pub fn file_root_asked() -> i64 {
    let pid = trap(N_MK_GETPID, 0, 0, 0, 0, 0);
    if pid <= 0 {
        return -3;
    }
    trap(N_MK_FILE_ROOT, pid as u64, 0, 0, 0, 0)
}

/// The caps a program this machine built is started with: the local ceiling,
/// cut to what this process holds, as the kernel bounds it.
pub fn caps() -> u64 {
    (0..64)
        .map(|b| 1u64 << b)
        .filter(|&bit| LOCAL_CEILING & bit != 0 && holds(bit))
        .fold(0, |a, b| a | b)
}

/// This machine's tag over `elf` holding `caps` (MkLocalSign): asked for its
/// length, then minted. A refusal is the kernel's errno.
pub fn tag(elf: &[u8], caps: u64) -> Result<Vec<u8>, i64> {
    let (ptr, len) = (elf.as_ptr() as u64, elf.len() as u64);
    let want = trap(N_MK_LOCAL_SIGN, ptr, len, caps, 0, 0);
    if want <= 0 {
        return Err(want);
    }
    let mut tag = vec![0u8; want as usize];
    let rc = trap(N_MK_LOCAL_SIGN, ptr, len, caps, tag.as_mut_ptr() as u64, tag.len() as u64);
    if rc < 0 {
        return Err(rc);
    }
    tag.truncate(rc as usize);
    Ok(tag)
}
