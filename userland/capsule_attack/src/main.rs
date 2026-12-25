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

//! The capsule of the attack suite. Test only: the kernel embeds it under
//! `nonos-capsule-attack`, which the selftest profile alone turns on and which
//! no release can carry (src/userspace/capsule_attack).
//!
//! Each attempt is one the capsule holds no right to, and each prints one line
//! once the kernel has answered: `[ATTACK] <name> refused: <how>`, or
//! `[ATTACK] <name> ESCAPED: <what>`.

#![no_std]
#![no_main]

mod ask;
mod attempts;
mod authority;
mod clipboard;
mod codes;
mod containment;
mod copy_flood;
mod deputy;
mod deputy_port;
mod disks;
mod errno;
mod gate;
mod life;
mod line;
mod load_flood;
mod map_flood;
mod market;
mod medium;
mod network;
mod peer_list;
mod protection;
mod raw_net;
mod reply_caller;
mod reply_escape;
mod reply_seen;
mod reply_take;
mod reply_twice;
mod reprotect;
mod served_alias;
mod served_alias_load;
mod served_alias_threads;
mod settle;
mod stage_asker;
mod stage_kill;
mod stage_mem;
mod stage_parent_kill;
mod stage_rate;
mod stage_selfkill;
mod stage_tail;
mod stage_victim;
mod stage_wire;
mod thread_churn;

/// # Safety
/// The kernel enters here once, on a fresh stack.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    // A process spawned for one attempt the kernel ends it for makes that
    // attempt alone (gate.rs).
    if let Some(n) = gate::chosen() {
        gate::run(n)
    }
    // A process whose end the kernel watches (life.rs).
    if let Some(n) = life::chosen() {
        life::run(n)
    }
    // First, so the checker pairs each refusal with the kernel
    // [CAP-DENY] line for this pid and those of no other.
    line::marker(b"[ATTACK-START] capsule pid ", u64::from(nonos_libc::mk_getpid()), b"\n");
    network::cap_escape();
    peer_list::peer_escape();
    peer_list::peer_repeat();
    raw_net::raw_escape();
    attempts::inbox_escape();
    reply_escape::reply_escape();
    reply_twice::reply_twice();
    authority::authority_escape();
    attempts::foreign_memory();
    protection::page_protection();
    reprotect::reprotect();
    attempts::register_service();
    medium::raw_disk();
    deputy::deputy_escape();
    market::market_escape();
    settle::settle_escape();
    clipboard::clipboard_escape();
    attempts::service_squat();
    copy_flood::copy_flood();
    thread_churn::thread_churn();
    served_alias::served_alias();
    map_flood::map_flood();
    // ADR 0004: each tries nothing, with a note, unless the store carries
    // the stage test capsules (stage_wire.rs).
    stage_rate::stage_rate();
    stage_kill::stage_kill();
    stage_selfkill::stage_selfkill();
    stage_parent_kill::stage_parent_kill();
    load_flood::load_flood();
    stage_tail::stage_tail();
    line::note(b"[ATTACK-DONE] capsule\n");
    // Last, because the second half ends the capsule.
    containment::spin();
    containment::fault()
}
