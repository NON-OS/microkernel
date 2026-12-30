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

//! When a program is named stuck, once and at most eight a boot, the servers
//! it waits on followed four deep with a ring shown, and none of it built
//! into a release.

use super::rule::{chain, line, stuck, Hop, Told, HOPS, LINE_MAX, STUCK_MS, TOLD_MAX};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");

fn src(path: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}{path}")).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn a_program_is_stuck_only_past_the_bound_on_both_sides() {
    assert_eq!(STUCK_MS, 5_000);
    let now = 100_000;
    assert!(stuck(now, now - STUCK_MS, Some(now - STUCK_MS)));
    assert!(!stuck(now, now - STUCK_MS + 1, Some(0)), "the message waited less");
    assert!(!stuck(now, 0, Some(now - STUCK_MS + 1)), "a thread read lately");
}

#[test]
fn a_program_that_never_reads_is_never_named() {
    assert!(!stuck(u64::MAX, 0, None));
}

/// A program of two threads, one asleep and one taking its messages: the
/// program's last read is the latest of its threads', so it is not stuck.
#[test]
fn the_threads_of_a_program_count_together() {
    let now = 60_000;
    let (asleep, draining) = (Some(1_000), Some(now - 100));
    let group = [asleep, draining].into_iter().flatten().max();
    assert!(!stuck(now, 1_000, group));
    assert!(stuck(now, 1_000, asleep), "the asleep thread alone would be named");
    let look = src("src/process/stuck/look.rs");
    assert!(look.contains("if group_of(pid) == group && last.is_none_or(|l| at > l) {"));
    assert!(look.contains("if !stuck(now, oldest, group_drained(group)) {"));
}

#[test]
fn a_program_is_told_once_until_it_reads_again_and_eight_at_most() {
    let mut t = Told::new();
    assert!(t.tell(70));
    assert!(!t.tell(70), "once");
    t.read_again(70);
    assert!(t.tell(70), "stuck again after reading");
    for g in 1..TOLD_MAX as u32 {
        assert!(t.tell(g));
    }
    assert!(!t.tell(999), "no ninth program");
    t.read_again(70);
    assert!(t.tell(70), "one already told may be told again");
}

#[test]
fn the_chain_follows_four_servers_and_shows_a_ring() {
    assert_eq!(HOPS, 4);
    let (pids, len, ring) =
        chain(78, |p| [(78, 40), (40, 12)].iter().find(|w| w.0 == p).map(|w| w.1));
    assert_eq!((&pids[..len], ring), (&[78, 40, 12][..], false));
    let (pids, len, ring) = chain(1, |p| Some(p + 1));
    assert_eq!((&pids[..len], ring), (&[1, 2, 3, 4, 5][..], false), "four hops past the first");
    let (pids, len, ring) = chain(5, |p| Some(if p == 5 { 6 } else { 5 }));
    assert_eq!((&pids[..len], ring), (&[5, 6][..], true));
}

#[test]
fn the_line_names_each_program_and_what_it_does() {
    let a = Hop {
        pid: 78,
        name: b"settings",
        state: b"sleeping",
        call: Some((20, 61_000)),
        deadline: Some((0, false)),
        queued: 3,
        user: Some((0x4000_1234, 0x7fff_0000)),
    };
    let b = Hop {
        pid: 12,
        name: b"policy",
        state: b"ready",
        call: None,
        deadline: Some((9_000, true)),
        queued: 0,
        user: None,
    };
    let mut out = [0u8; LINE_MAX];
    let n = line(&mut out, 7_500, b"proc.78", &[a, b], true);
    let said = std::str::from_utf8(&out[..n]).unwrap();
    assert_eq!(
        said,
        "[STUCK] unread 7500 ms in proc.78: 78 settings sleeping call 20 for 61000 ms asleep with no deadline \
         in the sleep table queued 3 rip 0x0000000040001234 rsp 0x000000007fff0000 -> 12 policy \
         ready until 9000 queued 0 -> ring"
    );
}

/// Each stamp, look and accessor of the stuck line sits behind the
/// development feature, and the module itself does: a release build has
/// neither the record nor the stamps on its system call path.
#[test]
fn a_release_has_neither_the_record_nor_the_stamps() {
    let gate = "#[cfg(feature = \"nonos-dev-attest\")]";
    let gated = |path: &str, line: &str| {
        let text = src(path);
        let at = text.find(line).unwrap_or_else(|| panic!("{path}: {line}"));
        let before = text[..at].trim_end().lines().last().unwrap_or("").trim();
        assert_eq!(before, gate, "{path}: {line}");
    };
    gated("src/process/mod.rs", "pub mod stuck;");
    gated("src/arch/x86_64/syscall/manager/entry.rs", "let pid = stamp_entry(number, frame);");
    gated("src/arch/x86_64/syscall/manager/entry.rs", "crate::process::stuck::leave(pid);");
    gated(
        "src/arch/x86_64/syscall/manager/entry.rs",
        "fn stamp_entry(number: u64, frame: *const u64) -> u32 {",
    );
    gated(
        "src/interrupts/isr/timer_trampoline/handler.rs",
        "if from_user {\n        let pid = crate::process::CURRENT_PID",
    );
    gated("src/ipc/nonos_inbox/inbox/traffic.rs", "crate::process::stuck::drained(self.owner);");
    gated("src/ipc/nonos_inbox/inbox/queue.rs", "pub(in crate::ipc::nonos_inbox) fn try_oldest(");
    gated("src/ipc/nonos_inbox/mod.rs", "pub mod stuck_scan;");
    gated("src/interrupts/timer/clock.rs", "if state::get_ticks() % STUCK_LOOK_TICKS == 0 {");
    gated("src/interrupts/timer/clock.rs", "const STUCK_LOOK_TICKS: u64 = 100;");
    gated(
        "src/process/scheduler/dispatch/sleep_table.rs",
        "pub fn deadline_of(pid: u32) -> Option<u64> {",
    );
    gated("src/process/scheduler/dispatch/mod.rs", "pub use sleep_table::deadline_of;");
    gated("src/syscall/microkernel/ipc/pending_reply/mod.rs", "mod waits_on;");
    gated(
        "src/syscall/microkernel/ipc/pending_reply/mod.rs",
        "pub(crate) use waits_on::server_of;",
    );
    gated(
        "src/syscall/microkernel/ipc/mod.rs",
        "pub(crate) use pending_reply::server_of as waits_on;",
    );
    let cargo = src("Cargo.toml");
    let defaults =
        cargo.split("default = [").nth(1).and_then(|r| r.split(']').next()).unwrap_or("");
    assert!(!defaults.contains("nonos-dev-attest"), "a default build is not a development one");
    let mut users = Vec::new();
    for entry in walk(&format!("{ROOT}src")) {
        let text = std::fs::read_to_string(&entry).unwrap();
        if text.contains("process::stuck::") && !entry.contains("/process/stuck/") {
            users.push(entry.replace(ROOT, ""));
        }
    }
    users.sort();
    assert_eq!(
        users,
        [
            "src/arch/x86_64/syscall/manager/entry.rs",
            "src/interrupts/isr/timer_trampoline/handler.rs",
            "src/interrupts/timer/clock.rs",
            "src/ipc/nonos_inbox/inbox/traffic.rs",
        ],
        "every caller of the record is one of the gated sites above"
    );
}

fn walk(dir: &str) -> Vec<String> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(p.to_str().unwrap()));
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p.to_str().unwrap().to_string());
        }
    }
    out
}
