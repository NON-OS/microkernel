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

//! The pure half of the register file of an aarch64 guest: the supervisor view
//! of it, the checks on the way back in, and the registers a program starts
//! on. Nothing here touches the machine; kernel_proofs mounts it.

use super::SavedUser;

/// x0 to x30, sp, pc, pstate: `struct sigcontext` `regs`, `sp`, `pc` and
/// `pstate`, without its leading fault address, which the supervisor learns
/// from the fault itself.
pub const WORDS: usize = 34;

/// The last address of the user half, as for every guest (peer_guard.rs).
const USER_VA_MAX: u64 = 0x0000_7FFF_FFFF_FFFF;

/// The condition flags, N Z C V, are those of the program. Every other PSTATE bit
/// a supervisor writes is dropped: the guest returns to EL0t in AArch64
/// state with no exception masked, no single step and no illegal state.
const USER_PSTATE: u64 = 0xF000_0000;

const PSTATE_MODE: u64 = 0x1F;

pub fn to_words(c: &SavedUser) -> [u64; WORDS] {
    let mut w = [0u64; WORDS];
    w[..31].copy_from_slice(&c.gprs);
    w[31] = c.sp_el0;
    w[32] = c.elr_el1;
    w[33] = c.spsr_el1;
    w
}

/// A context the guest may resume into, or None. The thread pointer is not
/// a register here (`resume` takes it), so `_tls` is unused, as is the
/// kernel stack, which `resume` fills in.
pub fn from_words(w: &[u64; WORDS], _tls: u64) -> Option<SavedUser> {
    let (sp, pc) = (w[31], w[32]);
    if pc > USER_VA_MAX || sp > USER_VA_MAX || sp == 0 {
        return None;
    }
    let mut gprs = [0u64; 31];
    gprs.copy_from_slice(&w[..31]);
    Some(SavedUser { gprs, sp_el0: sp, elr_el1: pc, spsr_el1: w[33] & USER_PSTATE, kernel_sp: 0 })
}

/// Everything zero but the entry point and the stack, at EL0t.
pub fn fresh(entry: u64, sp: u64) -> SavedUser {
    SavedUser { gprs: [0; 31], sp_el0: sp, elr_el1: entry, spsr_el1: 0, kernel_sp: 0 }
}

/// True for a context that returns to EL0t in AArch64 state, with pc and a
/// non-null sp in the low half.
pub fn sane(c: &SavedUser) -> bool {
    c.spsr_el1 & PSTATE_MODE == 0
        && c.elr_el1 <= USER_VA_MAX
        && c.sp_el0 <= USER_VA_MAX
        && c.sp_el0 != 0
}

/// Where a guest parked in a syscall resumes: the instruction after `svc`.
pub fn resume_pc(c: &SavedUser) -> u64 {
    c.elr_el1
}

/// The value the guest reads as the result of its call: x0.
pub fn set_return(c: &mut SavedUser, value: u64) {
    c.gprs[0] = value;
}

/// Where the guest resumes: elr_el1.
pub fn set_pc(c: &mut SavedUser, pc: u64) {
    c.elr_el1 = pc;
}

/// The stack pointer of the guest: sp_el0.
pub fn set_sp(c: &mut SavedUser, sp: u64) {
    c.sp_el0 = sp;
}

/// A clean context entering `pc` as a call with first argument `arg0`, at
/// EL0t: sp 128 bytes below `from` and 16-aligned, as AAPCS64 has sp at
/// a public interface (it has no red zone; the gap is spare), and x30 0, so
/// a handler that returned would jump to address 0.
pub fn enter_call(pc: u64, from: &SavedUser, arg0: u64) -> SavedUser {
    let mut c = fresh(pc, from.sp_el0.saturating_sub(128) & !15);
    c.gprs[0] = arg0;
    c
}
