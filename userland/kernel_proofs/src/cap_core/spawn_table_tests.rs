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

//! A spawn that cannot have its capability table is refused
//! (process/core/table): a process whose table cannot open is ended before
//! it starts and the spawn returns an error, and a thread that cannot join
//! the table is not started; and a delete, move or revoke without room for
//! the list of threads it wakes is refused before it runs. Read from the
//! sources, which build only in the kernel.

const CREATE: &str = include_str!("../../../../src/process/core/table/create.rs");
const THREAD: &str = include_str!("../../../../src/process/core/table/thread_spawn.rs");
const HELD: &str = include_str!("../../../../src/capabilities/held.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn a_process_with_no_table_is_not_made() {
    let c = flat(CREATE);
    let add = c.find("PROCESS_TABLE.add(pcb);").expect("the add");
    let open = c
        .find("crate::capabilities::held::open_process(pid,key,caps).then_some(()).ok_or_else(||no_table(pid))?;")
        .expect("the open is checked and refuses the spawn");
    assert!(add < open, "as on main, the table opens after the add");
    let end = c
        .find("fnno_table(pid:Pid)->Refused{crate::process::exit::teardown(")
        .expect("the refused process is ended");
    assert!(c[end..].contains("ERRNO_NOMEMasi32,false,);"));
}

#[test]
fn a_thread_with_no_room_in_the_table_is_not_started() {
    let t = flat(THREAD);
    assert!(t.contains("if!crate::capabilities::held::join_thread(thread.thread_group_id(),key,tid){returnErr(unstarted(tid,"));
}

#[test]
fn opening_and_joining_say_whether_they_did() {
    let h = flat(HELD);
    assert!(h.contains("#[must_use]pubfnopen_process(pid:Pid,key:usize,classes:u64)->bool{"));
    assert!(h.contains("#[must_use]pubfnjoin_thread(group:Pid,key:usize,tid:Pid)->bool{"));
}

#[test]
fn a_step_that_empties_slots_takes_its_room_before_it_runs() {
    let h = flat(HELD);
    let run = h.find("pubfnrun(caller:Pid,key:usize,call:Call)->Result<(),RunFail>{").expect("run");
    let room = h[run..].find("ifempties(call)&&!super::core::room::room_woken(h){return(Err(RunFail::NoMemory),Vec::new());}");
    let step = h[run..].find("run_as(h,caller,key,call)").expect("the step");
    assert!(room.is_some_and(|r| r < step), "the room comes first");
}
