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

//! The parent half of the spawn proof: one check per line, in order.

use super::children::*;
use super::create_meta::*;
use super::file_meta::*;
use super::files::*;
use super::limits::*;
use super::links::*;
use super::mappings::*;
use super::refusals::*;
use super::rename::*;
use super::socket2::*;
use super::stdin::*;
use super::store::{enter, wait, Store};
use super::tcp::*;
use super::tree::*;

pub(crate) const SELF: &str = "spawn_proof";
pub(super) const BASE: &str = "/capsules/spawn_proof";

pub(super) const CRYPTO: u64 = 1 << 5;

pub(super) fn report(name: &str, r: Result<String, String>) {
    match r {
        Ok(detail) => println!("NONOS spawn proof PASS {name}: {detail}"),
        Err(detail) => println!("NONOS spawn proof FAIL {name}: {detail}"),
    }
}

/// A check that may meet a refusal by design says SKIP and why.
fn report_checked(name: &str, r: Result<crate::datagram_refusal::Checked, String>) {
    use crate::datagram_refusal::Checked;
    match r {
        Ok(Checked::Skip(why)) => println!("NONOS spawn proof SKIP {name}: {why}"),
        Ok(Checked::Pass(detail)) => report(name, Ok(detail)),
        Err(detail) => report(name, Err(detail)),
    }
}

/// Init starts this capsule before the file service; a program launched
/// from the terminal never sees that, so wait up to 120 s for the image of
/// this program to answer (store.rs).
fn wait_for_store() -> Store {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    wait(
        &format!("{BASE}.elf"),
        |path| std::fs::metadata(path).is_ok(),
        || std::time::Instant::now() >= deadline,
        || std::thread::sleep(std::time::Duration::from_millis(250)),
    )
}

/// The suites the store carries, each started only when its image is there.
fn suites() {
    std_tests();
    crate::wasm_spec::run();
}

/// What the checks and the suites start from.
fn prepare() {
    // SAFETY: single-threaded here; nothing else reads the environment.
    unsafe { std::env::set_var("INHERITED", "from-parent") };
    let _ = std::fs::create_dir_all("/tmp/spawn_proof");
}

pub fn run() {
    enter(|line| println!("{line}"), wait_for_store, prepare, checks, suites);
}

fn checks() {
    report("roundtrip", roundtrip());
    report("busy", busy());
    report("inherited stdin", inherited_stdin());
    report("beyond-parent", beyond_parent());
    report("tampered", tampered());
    report("copy form", copy_form());
    report("cross-thread file", cross_thread_file());
    report("thread reads a program", thread_reads_program());
    report("relative mkdir", relative_mkdir());
    report("large copy", large_copy());
    report("read_dir and remove_dir_all", dir_tree());
    report("remap part of a mapping", remap_part());
    report("mmap flags", mmap_flags());
    report("write and execute refused", write_exec_refused());
    report("detached threads", detached_threads());
    report("stack guard page", stack_guard());
    report("stdout under a slow reader", stdout_backpressure());
    report("job stop and continue", crate::job_stop::check());
    report("stdout and stderr apart", crate::apart::streams_apart());
    report("null stderr, piped stdout", crate::stderr_ends::null_stderr());
    report("a small buffer reads a line in parts", crate::small_read::parts());
    report("the panic of a child on its stderr", crate::stderr_ends::panic_on_stderr());
    report("file permissions, times and locks", file_meta());
    report("rename and modified time", rename_and_mtime());
    report("symbolic links", symbolic_links());
    report("create_new is exclusive", create_new_exclusive());
    report_checked("udp timeouts and options", crate::net_udp::udp_options());
    report_checked("udp datagrams", crate::net_udp::udp_datagrams());
    report_checked("socket2 datagrams and timeouts", socket2_datagrams());
    tcp_stream_intact();
    tcp_across_threads();
    crate::local_build::run(report);
    if let Some(r) = crate::tls::run() {
        report("tls handshake", r);
    }
    if let Some(r) = crate::by_name::run() {
        report("connect by name", r);
    }
}
