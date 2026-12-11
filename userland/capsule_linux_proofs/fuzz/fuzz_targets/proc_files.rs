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

//! /proc/<pid>/stat, statm, status, cmdline, environ, comm and limits as
//! the personality renders them (made/proc/pid_files, pid_status, as they
//! ship), for a family in any state a guest can bring it to
//! (proc_state.rs): any name, ids, threads and masks, an argument block of
//! any bytes and size, and any measured use, nice values and limits behind
//! the host doubles. Nothing panics or overflows, and each file has the
//! shape Linux gives it (proc_files_check.rs).

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::linux::file::made::proc::pid_files::content;
use nonos_capsule_linux_proofs::linux::file::made::proc_files_check::*;
use nonos_capsule_linux_proofs::linux::file::made::proc_state::{any_family, ARGS_AT};

fn show(out: &[u8]) -> String {
    String::from_utf8_lossy(out).into_owned()
}

fuzz_target!(|data: &[u8]| {
    let (view, image) = any_family(data);
    for p in &view.procs {
        let file = |tid: u32, name: &[u8]| content(p, tid, name).expect("a pid file missing");
        for tid in p.tids.iter().map(|t| t.0).chain([p.ns]) {
            let (stat, status) = (file(tid, b"stat"), file(tid, b"status"));
            assert!(stat_ok(p, tid, &stat), "{:?} named {:?}", show(&stat), p.exe.comm);
            assert!(status_ok(p, &status), "{:?} named {:?}", show(&status), p.exe.comm);
        }
        assert!(statm_ok(&file(p.ns, b"statm")), "statm malformed");
        assert_eq!(file(p.ns, b"comm"), [&p.exe.comm[..], b"\n"].concat());
        let (args, env, end) = (p.exe.args, p.exe.env, p.exe.end);
        let mine = if p.ns == view.procs[0].ns { &image[..] } else { &[] };
        assert!(memory_ok(&file(p.ns, b"cmdline"), mine, ARGS_AT, args, env), "cmdline");
        assert!(memory_ok(&file(p.ns, b"environ"), mine, ARGS_AT, env, end), "environ");
        assert!(limits_ok(&file(p.ns, b"limits")), "limits malformed");
    }
});
