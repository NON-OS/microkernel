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

// RDRAND is an unprivileged instruction, so a ring-3 capsule may execute it
// directly. It is the on-die NIST SP800-90 DRBG and stays available even when
// the kernel entropy pool is momentarily unreachable (as under a hypervisor
// that starves the entropy capsule), so it is the hardware source of the keyring
// of last resort for key material. Never a fallback to a clock or counter: a
// draw either yields real hardware entropy or reports failure.

/// Whether the CPU has RDRAND: leaf 1, ECX bit 30. Executing it where it is
/// absent raises #UD, so every draw asks first.
#[cfg(target_arch = "x86_64")]
fn has_rdrand() -> bool {
    core::arch::x86_64::__cpuid(1).ecx & (1 << 30) != 0
}

/// Whether the CPU has RDSEED: leaf 7 subleaf 0, EBX bit 18, asked only
/// when leaf 7 exists. Hypervisors often mask it where RDRAND stays.
#[cfg(target_arch = "x86_64")]
fn has_rdseed() -> bool {
    core::arch::x86_64::__cpuid(0).eax >= 7
        && core::arch::x86_64::__cpuid_count(7, 0).ebx & (1 << 18) != 0
}

#[cfg(target_arch = "x86_64")]
fn rdrand64() -> Option<u64> {
    if !has_rdrand() {
        return None;
    }
    // The Intel guidance is to retry a bounded number of times; ten is the
    // documented ceiling before treating the DRBG as unavailable.
    for _ in 0..10 {
        let val: u64;
        let ok: u8;
        // SAFETY: RDRAND is present (has_rdrand) and unprivileged; it writes
        // the two output registers and CF, which setc reads, and no memory.
        unsafe {
            core::arch::asm!(
                "rdrand {v}",
                "setc {c}",
                v = out(reg) val,
                c = out(reg_byte) ok,
                options(nostack, nomem),
            );
        }
        if ok != 0 && val != 0 {
            return Some(val);
        }
    }
    None
}

#[cfg(target_arch = "x86_64")]
fn rdseed64() -> Option<u64> {
    if !has_rdseed() {
        return None;
    }
    for _ in 0..10 {
        let val: u64;
        let ok: u8;
        // SAFETY: RDSEED is present (has_rdseed) and unprivileged; it writes
        // the two output registers and CF, which setc reads, and no memory.
        unsafe {
            core::arch::asm!(
                "rdseed {v}",
                "setc {c}",
                v = out(reg) val,
                c = out(reg_byte) ok,
                options(nostack, nomem),
            );
        }
        if ok != 0 {
            return Some(val);
        }
    }
    None
}

#[cfg(not(target_arch = "x86_64"))]
fn rdrand64() -> Option<u64> {
    None
}

#[cfg(not(target_arch = "x86_64"))]
fn rdseed64() -> Option<u64> {
    None
}

/// Fill `buf` with hardware entropy drawn eight bytes at a time. Each word
/// prefers a fresh RDSEED (full-entropy seed) and falls back to RDRAND. Returns
/// false, and leaves nothing partial to rely on, if the hardware DRBG cannot be
/// read; the caller wipes and reports failure rather than proceed.
pub fn fill_hardware(buf: &mut [u8]) -> bool {
    let mut off = 0;
    while off < buf.len() {
        let word = match rdseed64().or_else(rdrand64) {
            Some(w) => w,
            None => return false,
        };
        let bytes = word.to_le_bytes();
        let take = core::cmp::min(8, buf.len() - off);
        buf[off..off + take].copy_from_slice(&bytes[..take]);
        off += take;
    }
    true
}
