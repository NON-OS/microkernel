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

//! The kernel calls of the ADR 0004 stage checks, by tag as raw.rs makes
//! them. In the first release the installer alone stages an image in
//! frames, for the sender it serves, so each staged load here is an
//! `OP_LOAD_BY_NAME` of `stage_pad`, a test capsule of 4 096 pages (16 MiB,
//! userland/capsule_stage_pad) the store of the stage lane alone carries
//! (mk/43-store-stage.mk). It needs no more than CoreExec, IPC and Memory
//! and exits at once.

use crate::raw::{call4, tag4, trap};

pub const PAD: &[u8] = b"stage_pad";
/// Where the store keeps it: the checks run only when it is there.
pub const PAD_IMAGE: &str = "/capsules/stage_pad";
pub const PAD_FRAMES: u64 = 4_096;
/// FRAME_RESERVE of the kernel (src/elf/loader/core/image_pages.rs).
pub const FRAME_RESERVE: u64 = 4_096;
pub const ENOMEM: i64 = -12;

const MSVL: u64 = tag4(b"MSVL");
const MICL: u64 = tag4(b"MICL");
const MKIL: u64 = tag4(b"MKIL");
const MPAL: u64 = tag4(b"MPAL");
const MGPD: u64 = tag4(b"MGPD");
const MEXG: u64 = tag4(b"MEXG");
const SIGKILL: u64 = 9;
/// OP_LOAD_BY_NAME (capsule_installer protocol/types.rs).
const OP_LOAD_BY_NAME: u16 = 4;
const HDR: usize = 8;

/// How a load ended: a child, a refusal the installer or the kernel gave
/// in the status word, or a call the kernel refused or that timed out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Child(u32),
    Refused(i64),
    Call(i64),
}

/// The port of the installer, or None in an image without one.
pub fn installer() -> Option<u64> {
    let (name, mut port, mut owner) = (b"installer", 0u32, 0u32);
    let ports = (&mut port as *mut u32 as u64, &mut owner as *mut u32 as u64);
    let rc = call4(MSVL, name.as_ptr() as u64, name.len() as u64, ports.0, ports.1);
    (rc == 0 && port != 0).then_some(u64::from(port))
}

/// One load of `name` waited for at most `wait_ms`, the caps of its
/// manifest asked and no argument.
pub fn load(port: u64, name: &[u8], wait_ms: u64) -> Answer {
    let Ok(len) = u8::try_from(name.len()) else { return Answer::Refused(-22) };
    // seq(4) | op(2) | 0(2) | requested_caps(8) | name_len(1) | name.
    let mut req = Vec::with_capacity(HDR + 9 + name.len());
    req.extend_from_slice(&1u32.to_le_bytes());
    req.extend_from_slice(&OP_LOAD_BY_NAME.to_le_bytes());
    req.extend_from_slice(&[0; 10]);
    req.push(len);
    req.extend_from_slice(name);
    let mut back = [0u8; 32];
    let a = [port, req.as_ptr() as u64, req.len() as u64, back.as_mut_ptr() as u64, 32, wait_ms];
    let rc = trap(MICL, a);
    if rc < 0 {
        return Answer::Call(rc);
    }
    let status = i32::from_le_bytes([back[4], back[5], back[6], back[7]]);
    match (rc as usize >= HDR + 4, status) {
        (_, s) if s != 0 => Answer::Refused(i64::from(s)),
        (true, _) => Answer::Child(u32::from_le_bytes([back[8], back[9], back[10], back[11]])),
        (false, _) => Answer::Call(-71),
    }
}

/// The pid of the calling thread, 0 if the kernel would not say.
pub fn my_tid() -> u32 {
    u32::try_from(call4(MGPD, 0, 0, 0, 0)).unwrap_or(0)
}

pub fn kill(pid: u32) -> i64 {
    call4(MKIL, u64::from(pid), SIGKILL, 0, 0)
}

pub fn alive(pid: u32) -> bool {
    call4(MPAL, u64::from(pid), 0, 0, 0) == 1
}

/// End the whole thread group of the caller, the thread inside a load
/// with it; returns only if the kernel refused, with the code to exit.
pub fn end_group() -> i32 {
    let rc = call4(MEXG, 0, 0, 0, 0);
    i32::try_from(rc).map_or(6, |rc| rc.saturating_neg().max(6))
}
