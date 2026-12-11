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

//! The three registers generic guest code sets by name: the value a call
//! returns, where the thread resumes, and its stack.

use crate::arch::context::SavedUser;

/// The value the guest reads as the result of its call: rax.
pub fn set_return(c: &mut SavedUser, value: u64) {
    c.rax = value;
}

/// Where the guest resumes: rip.
pub fn set_pc(c: &mut SavedUser, pc: u64) {
    c.rip = pc;
}

/// The stack pointer of the guest: rsp.
pub fn set_sp(c: &mut SavedUser, sp: u64) {
    c.rsp = sp;
}

/// A clean context entering `pc` as a call with first argument `arg0`, on
/// the stack of `from` below its 128-byte red zone: rsp 16-aligned less the
/// 8 the return address of a call takes, as the ABI has it at a function first
/// instruction.
pub fn enter_call(pc: u64, from: &SavedUser, arg0: u64) -> SavedUser {
    let sp = (from.rsp.saturating_sub(128) & !15).saturating_sub(8);
    let mut c = super::start::fresh(pc, sp);
    c.rdi = arg0;
    c
}
