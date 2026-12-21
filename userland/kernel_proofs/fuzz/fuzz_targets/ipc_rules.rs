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

//! Any facts and numbers through three of the kernel's IPC and ABI rules,
//! mounted by path as the kernel builds them: a service's answer lands only
//! in the inbox its live, reachable caller still owns, a message is never
//! queued after now, and only the retired numbers are refused as retired.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/ipc/enqueued_at.rs"]
mod enqueued_at;
#[path = "../../../../src/syscall/microkernel/errnos.rs"]
mod errnos;
#[path = "../../../../src/syscall/microkernel/ipc/reply_dest.rs"]
mod reply_dest;
#[path = "../../../../src/syscall/microkernel/retired.rs"]
mod retired;

use reply_dest::{Facts, Owner};

fn word(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(core::array::from_fn(|j| *b.get(i * 8 + j).unwrap_or(&0)))
}

fuzz_target!(|data: &[u8]| {
    let Some((&f, b)) = data.split_first() else { return };
    let inboxes = ["proc.7", "reply.7", "reply.8"];
    let (caller, pid) = (u32::from(f >> 6 & 1) + 7, (word(b, 0) as u32 & 1) + 7);
    let owner = [Owner::Missing, Owner::Kernel, Owner::Pid(pid)][usize::from(f >> 4 & 3) % 3];
    let facts = Facts {
        recorded: inboxes[usize::from(f & 3) % 3],
        names_now: inboxes[usize::from(f >> 2 & 3) % 3],
        named: f & 0x80 != 0,
        owner,
        caller,
        alive: word(b, 1) & 1 != 0,
        reachable: word(b, 1) & 2 != 0,
    };
    if reply_dest::admit(&facts).is_ok() {
        assert!(facts.alive && facts.reachable && facts.names_now == facts.recorded);
        assert!(match owner {
            Owner::Pid(p) => p == caller,
            Owner::Kernel => facts.named,
            Owner::Missing => false,
        });
    }
    let (uptime, stamp_now, stamped) = (word(b, 2), word(b, 3), word(b, 4));
    let at = enqueued_at::enqueued_uptime(uptime, stamp_now, stamped);
    assert!(at <= uptime, "a message is never queued after now");
    if stamped >= stamp_now {
        assert_eq!(at, uptime, "a stamp in the future reads as now");
    }
    let nr = word(b, 5) % 4 + u64::from(u32::from_le_bytes(*b"MBGL")) * (word(b, 6) & 1);
    let retired = retired::RETIRED.iter().any(|t| u64::from(u32::from_le_bytes(*t)) == nr);
    assert_eq!(retired::handle(nr), retired.then_some(errnos::ERRNO_INVAL));
    assert_eq!(retired::handle(u64::from(u32::from_le_bytes(*b"MLRN"))), Some(errnos::ERRNO_INVAL));
});
