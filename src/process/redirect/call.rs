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

//! The `MkThreadRedirect` call (adr/0002-thread-redirect.md): op 0 sets the
//! the handler of the process, op 1 marks one of its threads, op 2 returns the
//! calling thread to the context its redirect took it from.

use super::decide::{self, Op, Refusal, Target};
use super::state::{forget_thread, handler_of, mark, pending, set_handler, with_slots};
use super::USER_VA_MAX;
use crate::syscall::microkernel::errnos::{
    ERRNO_BUSY, ERRNO_INVAL, ERRNO_NOMEM, ERRNO_PERM, ERRNO_SRCH,
};

pub fn sys_thread_redirect(op: u64, a1: u64, _a2: u64) -> i64 {
    let Some(caller) = crate::process::current_pid() else {
        return ERRNO_INVAL;
    };
    // A caller with no thread group has no handler to set or redirect to;
    // reading it as group 0 would act on the handler of group 0.
    let Some(group) = group_of(caller) else {
        return ERRNO_INVAL;
    };
    match decide::op(op) {
        None => ERRNO_INVAL,
        Some(Op::Set) => match decide::handler(a1, USER_VA_MAX) {
            Ok(h) => {
                set_handler(group, h);
                0
            }
            Err(r) => errno(r),
        },
        Some(Op::Redirect) => {
            let tid = u32::try_from(a1).ok();
            let target = Target {
                group: tid.and_then(group_of),
                is_guest: tid.is_some_and(crate::process::foreign::is_foreign),
                pending: tid.is_some_and(pending),
            };
            match decide::redirect(a1, caller, group, handler_of(group), target) {
                Ok(tid) if !mark(tid) => ERRNO_NOMEM,
                // Torn down since it was asked: its forget may have run
                // before the mark (it turns Zombie first), so the mark goes.
                Ok(tid) if !alive(tid) => {
                    forget_thread(tid);
                    ERRNO_SRCH
                }
                Ok(_) => 0,
                Err(r) => errno(r),
            }
        }
        Some(Op::Resume) => resume(caller),
    }
}

fn resume(caller: u32) -> i64 {
    // The FPU state goes back under the lock, from the slot it was kept in;
    // the context leaves it by value, as `resume` never returns. On aarch64
    // the SME area of the handler moves into the slot here, so nothing is freed.
    let ctx = with_slots(|slots| {
        let (ctx, fpu) = slots.resume(caller)?;
        crate::arch::guest::fpu_give_back(fpu);
        Some(ctx)
    });
    let Some(ctx) = ctx else {
        return ERRNO_INVAL;
    };
    let tls = crate::process::with_process(caller, |p| p.get_tls_base()).unwrap_or(0);
    // SAFETY: the context is the one the tick took from this very thread in
    // user mode (tick_hold), so its selectors, pc and stack are user ones,
    // and the address space installed is the running thread.
    unsafe { crate::arch::guest::resume(ctx, tls) }
}

fn alive(tid: u32) -> bool {
    use crate::process::core::ProcessState::{Terminated, Zombie};
    crate::process::with_process(tid, |p| !matches!(*p.state.lock(), Zombie(_) | Terminated(_)))
        .unwrap_or(false)
}

fn group_of(tid: u32) -> Option<u32> {
    crate::process::with_process(tid, |p| p.thread_group_id())
}

const fn errno(r: Refusal) -> i64 {
    match r {
        Refusal::Invalid => ERRNO_INVAL,
        Refusal::NoThread => ERRNO_SRCH,
        Refusal::Guest => ERRNO_PERM,
        Refusal::Busy => ERRNO_BUSY,
    }
}
