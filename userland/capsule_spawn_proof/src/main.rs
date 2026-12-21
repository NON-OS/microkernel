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

//! std::process on NONOS, end to end. Started at boot holding ProcessSpawn,
//! the parent runs itself as a child through the Command of std and checks every
//! channel between them, then the refusals the kernel owes it. Each check is
//! one PASS or FAIL line on the serial console.

mod apart;
mod by_name;
mod child;
mod copy_form;
mod copy_verdict;
mod datagram_refusal;
mod flood;
mod job_stop;
mod latency;
mod local_build;
mod local_peer;
mod net_udp;
mod overflow;
mod overflow_verdict;
mod parent;
mod raw;
mod small_read;
mod split;
mod stage_child;
mod stage_kill;
mod stage_kill_points;
mod stage_mem;
mod stage_parent_death;
mod stage_reserve;
mod stage_suite;
mod stage_wire;
mod stderr_ends;
mod stdin_relay;
mod tls;
mod wasm_spec;

fn main() {
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("child") {
        std::process::exit(child::run());
    }
    if mode.as_deref() == Some("copy") {
        std::process::exit(copy_form::run());
    }
    if mode.as_deref() == Some("copied") {
        std::process::exit(0);
    }
    if mode.as_deref() == Some("stdin-middle") {
        std::process::exit(stdin_relay::middle());
    }
    if mode.as_deref() == Some("stdin-echo") {
        std::process::exit(stdin_relay::echo());
    }
    if mode.as_deref() == Some("count") {
        std::process::exit(job_stop::count());
    }
    if mode.as_deref() == Some("local") {
        std::process::exit(local_build::child());
    }
    if mode.as_deref() == Some("sign") {
        std::process::exit(local_build::sign_child(false));
    }
    if mode.as_deref() == Some("sign-thread") {
        std::process::exit(local_build::sign_child(true));
    }
    if mode.as_deref() == Some("flood") {
        std::process::exit(flood::run());
    }
    if mode.as_deref() == Some("split") {
        std::process::exit(split::run());
    }
    if mode.as_deref() == Some("split-panic") {
        std::process::exit(split::panic());
    }
    if mode.as_deref() == Some("overflow") {
        std::process::exit(overflow::run());
    }
    if let Some(code) = stage_mode(mode.as_deref()) {
        std::process::exit(code);
    }
    parent::run();
    latency::run();
    stage_suite::run();
}

/// The child halves of the stage checks (stage_child.rs), by mode.
fn stage_mode(mode: Option<&str>) -> Option<i32> {
    match mode? {
        "stage-kill" => Some(stage_child::group_end()),
        "stage-sender" => Some(stage_child::sender_killed()),
        "stage-go" => Some(stage_child::go()),
        _ => None,
    }
}
