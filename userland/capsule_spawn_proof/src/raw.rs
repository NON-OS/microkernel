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

//! The two kernel calls the refusal checks make directly: a request std's
//! Command never sends (capabilities past the parent's, a tampered image),
//! and calls from a child that holds no ProcessSpawn.

pub const EPERM: i64 = -1;
pub const EACCES: i64 = -13;
pub const EINVAL: i64 = -22;


pub const fn tag4(b: &[u8; 4]) -> u64 {
    (b[0] as u64) | ((b[1] as u64) << 8) | ((b[2] as u64) << 16) | ((b[3] as u64) << 24)
}

pub const MSPN: u64 = tag4(b"MSPN");
pub const MCLD: u64 = tag4(b"MCLD");
pub const MMAP: u64 = tag4(b"MMAP");
pub const MUMP: u64 = tag4(b"MUMP");
pub const MPIN: u64 = tag4(b"MPIN");
pub const MOUT: u64 = tag4(b"MOUT");
pub const MWAT: u64 = tag4(b"MWAT");
pub const PROCESS_SPAWN: u64 = 1 << 44;
pub const ETIMEDOUT: i64 = -110;

/// One kernel call with up to six arguments; the unused ones go as zero.
pub fn trap(nr: u64, a: [u64; 6]) -> i64 {
    let ret: i64;
    // SAFETY: the NONOS syscall ABI on each architecture, as the std layer's
    // pal trap uses it: x86_64 syscall (number in rax, arguments in rdi, rsi,
    // rdx, r10, r8 and r9; the instruction clobbers rcx and r11), aarch64
    // svc #0 (x8, x0..x5) and riscv64 ecall (a7, a0..a5). The result comes
    // back in rax, x0 or a0. Callers pass valid pointer and length pairs for
    // whatever a tag reads or writes; nothing is borrowed past the call.
    unsafe {
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!("syscall", inlateout("rax") nr as i64 => ret, in("rdi") a[0],
            in("rsi") a[1], in("rdx") a[2], in("r10") a[3], in("r8") a[4], in("r9") a[5],
            lateout("rcx") _, lateout("r11") _, options(nostack));
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!("svc #0", inlateout("x0") a[0] => ret, in("x1") a[1], in("x2") a[2],
            in("x3") a[3], in("x4") a[4], in("x5") a[5], in("x8") nr, options(nostack));
        #[cfg(target_arch = "riscv64")]
        core::arch::asm!("ecall", inlateout("a0") a[0] => ret, in("a1") a[1], in("a2") a[2],
            in("a3") a[3], in("a4") a[4], in("a5") a[5], in("a7") nr, options(nostack));
    }
    ret
}

pub fn call1(nr: u64, a0: u64) -> i64 {
    trap(nr, [a0, 0, 0, 0, 0, 0])
}

pub fn call4(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> i64 {
    trap(nr, [a0, a1, a2, a3, 0, 0])
}

#[repr(C)]
pub struct SpawnRequest {
    pub elf_ptr: u64,
    pub cert_ptr: u64,
    pub manifest_ptr: u64,
    pub trailer_ptr: u64,
    pub requested_caps: u64,
    pub args_ptr: u64,
    pub elf_len: u32,
    pub cert_len: u32,
    pub manifest_len: u32,
    pub trailer_len: u32,
    pub args_len: u32,
    pub reserved: u32,
}

pub struct Files {
    pub elf: Vec<u8>,
    pub cert: Vec<u8>,
    pub manifest: Vec<u8>,
    pub trailer: Vec<u8>,
}

impl Files {
    pub fn read(base: &str) -> std::io::Result<Files> {
        let r = |ext: &str| std::fs::read(format!("{base}{ext}"));
        Ok(Files {
            elf: r(".elf")?,
            cert: r(".nonos_id_cert.bin")?,
            manifest: r(".manifest.bin")?,
            trailer: r(".zk_trailer.bin")?,
        })
    }

    pub fn spawn(&self, requested_caps: u64, args: &[u8]) -> i64 {
        let req = SpawnRequest {
            elf_ptr: self.elf.as_ptr() as u64,
            cert_ptr: self.cert.as_ptr() as u64,
            manifest_ptr: self.manifest.as_ptr() as u64,
            trailer_ptr: self.trailer.as_ptr() as u64,
            requested_caps,
            args_ptr: args.as_ptr() as u64,
            elf_len: self.elf.len() as u32,
            cert_len: self.cert.len() as u32,
            manifest_len: self.manifest.len() as u32,
            trailer_len: self.trailer.len() as u32,
            args_len: args.len() as u32,
            reserved: 0,
        };
        call1(MSPN, &req as *const SpawnRequest as u64)
    }
}
