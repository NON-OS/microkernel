// NONOS Operating System (AGPL-3.0-or-later)
//! The `rt_sigframe` arm64 Linux puts on the stack of a thread to enter a signal
//! handler, built and read back. Pure, like sigframe_build and
//! sigframe_read for x86-64, so the layout is checked by a round trip.
//!
//! Linux v6.12 arch/arm64: the 128-byte siginfo at +0, then the ucontext at
//! +128: uc_flags, uc_link, the 24-byte uc_stack at +16, uc_sigmask at +40,
//! and uc_mcontext, 16-aligned, at +176. The sigcontext is fault_address,
//! regs[31], sp, pc and pstate, then 4096 bytes of records at +288. Above
//! the frame sits a frame record, the interrupted x29 and x30, which the
//! the x29 points of handler at so a backtrace walks through it.
//!
//! The records hold only the terminator. The FP/SIMD registers stay with the
//! kernel across a handler (signal_fpu), which puts them back at
//! rt_sigreturn whatever the frame says, so no fpsimd record is written and
//! none is read.

use alloc::vec::Vec;

use super::sigframe::{Entry, INFO_LEN};

/// x0 to x30, sp, pc, pstate: the words of the kernel for an arm64 guest.
pub const WORDS: usize = 34;
const UC_OFF: usize = INFO_LEN;
const STACK_OFF: usize = 16;
const SIGMASK_OFF: usize = 40;
const MCONTEXT_OFF: usize = 176;
/// regs[0] within the sigcontext, after fault_address.
const REGS_OFF: usize = 8;
const RESERVED_OFF: usize = 288;
const RESERVED_LEN: usize = 4096;
/// siginfo, then the ucontext through the end of its records.
pub const FRAME_SIZE: usize = UC_OFF + MCONTEXT_OFF + RESERVED_OFF + RESERVED_LEN;
const RECORD_SIZE: u64 = 16;
/// PSTATE.BTYPE, cleared for a handler as Linux clears it.
const BTYPE: u64 = 0b11 << 10;
const SP: usize = 31;
const PC: usize = 32;
const PSTATE: usize = 33;

fn put(buf: &mut [u8], at: usize, v: u64) {
    buf[at..at + 8].copy_from_slice(&v.to_le_bytes());
}

fn word(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// The frame record address and bytes, the frame address and bytes, and
/// the registers that enter the handler.
pub type Built = (u64, [u8; 16], u64, Vec<u8>, [u64; WORDS]);

/// `None` if the stack is too low.
pub fn build(regs: &[u64; WORDS], e: &Entry) -> Option<Built> {
    let top = e.alt_top.unwrap_or(regs[SP]);
    let record = top.checked_sub(RECORD_SIZE)? & !15;
    let frame = record.checked_sub(FRAME_SIZE as u64)? & !15;
    let mut rec = [0u8; 16];
    rec[..8].copy_from_slice(&regs[29].to_le_bytes());
    rec[8..].copy_from_slice(&regs[30].to_le_bytes());
    let mut buf = alloc::vec![0u8; FRAME_SIZE];
    buf[..INFO_LEN].copy_from_slice(e.info);
    let st = UC_OFF + STACK_OFF;
    put(&mut buf, st, e.stack[0]);
    buf[st + 8..st + 12].copy_from_slice(&(e.stack[1] as u32).to_le_bytes());
    put(&mut buf, st + 16, e.stack[2]);
    put(&mut buf, UC_OFF + SIGMASK_OFF, e.blocked);
    let mc = UC_OFF + MCONTEXT_OFF;
    for (i, w) in regs.iter().enumerate() {
        put(&mut buf, mc + REGS_OFF + i * 8, *w);
    }
    let mut out = *regs;
    out[0] = u64::from(e.signum);
    out[1] = frame;
    out[2] = frame + UC_OFF as u64;
    out[29] = record;
    out[30] = e.restorer;
    out[SP] = frame;
    out[PC] = e.handler;
    out[PSTATE] = regs[PSTATE] & !BTYPE;
    Some((record, rec, frame, buf, out))
}

/// The registers a returning frame carries. `frame` is the bytes at the
/// guest sp when it calls rt_sigreturn, which is the address of the frame.
pub fn returned(frame: &[u8]) -> Option<[u64; WORDS]> {
    let mc = UC_OFF + MCONTEXT_OFF;
    let mut out = [0u64; WORDS];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = word(frame, mc + REGS_OFF + i * 8)?;
    }
    Some(out)
}

/// The mask a returning frame restores, from uc_sigmask.
pub fn returned_mask(frame: &[u8]) -> Option<u64> {
    word(frame, UC_OFF + SIGMASK_OFF)
}

/// uc_stack as the handler left it: ss_sp, ss_flags, ss_size.
pub fn returned_stack(frame: &[u8]) -> Option<[u64; 3]> {
    let st = UC_OFF + STACK_OFF;
    let flags = u32::from_le_bytes(frame.get(st + 8..st + 12)?.try_into().ok()?);
    Some([word(frame, st)?, u64::from(flags), word(frame, st + 16)?])
}
