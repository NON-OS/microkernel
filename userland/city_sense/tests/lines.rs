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
//! The lines are read as the kernel and the box write them: the format
//! strings are checked in their own sources, so a change there fails here
//! rather than going quietly unread.

use city_sense::lines::{box_report, field, refusal, Refused};

const DENY: &str = include_str!("../../../src/syscall/contract/dispatch.rs");
const KILL: &str = include_str!("../../../src/syscall/contract/deny/line.rs");
const BOX: &str = include_str!("../../capsule_linux/src/linux/boxed/line.rs");
const IPC: &str = include_str!("../../../src/syscall/microkernel/ipc/send_caps.rs");
const INBOX: &str = include_str!("../../../src/syscall/microkernel/ipc/send_caps_inbox.rs");

#[test]
fn the_formats_are_the_ones_the_sources_write() {
    assert!(DENY.contains(r#""[CAP-DENY] pid={} syscall={:?}({})""#));
    assert!(KILL.contains(
        r#""[CAP-KILL] pid={} capsule={} syscall={:?}({:#x}) allowlist=manifest:{:#x}""#
    ));
    for piece in [
        "[BOX] v={VERSION} preset={}",
        " policy={}",
        " refused={}",
        " {}={}",
        " started={started} exit={}",
    ] {
        assert!(BOX.contains(piece), "{piece}");
    }
}

#[test]
fn deny_and_kill_lines_read_whole_or_not_at_all() {
    let deny = refusal("[CAP-DENY] pid=7 syscall=MkLogTail(1196379981)").unwrap().unwrap();
    assert_eq!(deny, Refused { pid: 7, syscall: 1196379981, killed: false, capsule: None });
    let kill = refusal(
        "x [CAP-KILL] pid=7 capsule=hello syscall=MkDebug(0x44424747) allowlist=manifest:0x1",
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        kill,
        Refused { pid: 7, syscall: 0x4442_4747, killed: true, capsule: Some("hello") }
    );
    assert!(refusal("[CAP-DENY] pid=x syscall=A(1)").is_err(), "a pid that does not read");
    assert!(refusal("[CAP-KILL] pid=1 syscall=A(0x1)").is_err(), "a kill line names its capsule");
    assert_eq!(refusal("[IPC-DENY] pid=1 syscall=A(1)"), Ok(None), "and other lines are not ours");
}

#[test]
fn a_refused_ipc_send_is_known_and_is_not_a_syscall_refusal() {
    assert!(IPC.contains(r#""[CAP-DENY] pid={} ipc to {} needs caps {:#x}, holds {:#x}""#));
    assert!(
        INBOX.contains(r#""[CAP-DENY] pid={} ipc to pid {} fails a gate it serves, holds {:#x}""#)
    );
    for line in [
        "[KLOG WARN] [CAP-DENY] pid=46 ipc to net.nym needs caps 0xc, holds 0x80001959",
        "[CAP-DENY] pid=46 ipc to pid 12 fails a gate it serves, holds 0x8",
        "[CAP-DENY] pid=28 (vfs_pool) ipc to pid 47 (app.city): serves nothing on its signed peer list",
        "[KLOG WARN] [CAP-DENY] pid=8 (compositor) lookup driver.hv_synthvid0: not on its signed peer list",
    ] {
        assert_eq!(refusal(line), Ok(None), "{line}");
    }
    assert!(refusal("[CAP-DENY] pid=46 syscall=Ipc").is_err(), "a syscall line still reads whole");
}

#[test]
fn a_box_line_needs_every_kind_and_a_whole_policy() {
    let policy = "0f".repeat(32);
    let kinds =
        "write=1 network=0 exec=2 jit=0 display=0 models=0 call=4 barred=0 unserved=1 memory=3";
    let line = format!("[BOX] v=2 preset=learn enforced=no policy={policy} refused=11 {kinds} started=no exit=127 source=capsule_linux");
    let b = box_report(&line).unwrap().unwrap();
    assert_eq!(
        (b.preset, b.policy[0], b.refused, b.started, b.exit),
        ("learn", 0x0f, [1, 0, 2, 0, 0, 0, 4, 0, 1, 3], false, 127)
    );
    assert!(box_report(&line.replace(" call=4", "")).is_err());
    assert!(box_report(&line.replace(" memory=3", "")).is_err(), "v2 names its memory count");
    assert!(box_report(&line.replace(&policy, "0f")).is_err());
    assert_eq!(box_report("[BOX] v=3 preset=x"), Ok(None), "another version is not this reader's");
    assert_eq!(field("a=1 ba=2", "a"), Some("1"));
    assert_eq!(field("ba=2", "a"), None);
}

/// A line of BOX REPORT v1, from a log written before the memory kind,
/// reads with no memory refusal.
#[test]
fn a_v1_box_line_from_an_older_log_reads_with_no_memory_refusal() {
    let policy = "0f".repeat(32);
    let kinds = "write=1 network=0 exec=2 jit=0 display=0 models=0 call=4 barred=0 unserved=1";
    let line = format!("[BOX] v=1 preset=strict policy={policy} refused=8 {kinds} started=yes exit=0 source=capsule_linux");
    let b = box_report(&line).unwrap().unwrap();
    assert_eq!(b.refused, [1, 0, 2, 0, 0, 0, 4, 0, 1, 0]);
    assert!(box_report(&line.replace(" call=4", "")).is_err(), "v1 still names its nine");
}
