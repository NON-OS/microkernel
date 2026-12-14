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

//! What a call refused on purpose answers (serve/refused_own.rs): ENOSYS
//! for the calls of a feature this kernel is built without and the ones
//! Linux added after the release uname names, EPERM for the ones Linux
//! keeps for a privileged caller, and nothing for a call that is served.

use crate::linux::abi::errno::{ENOSYS, EPERM};
use crate::linux::serve::refused_own::decided;

/// The call numbers of the x86_64 table, by name.
const TABLE: &str = include_str!("../../../capsule_linux/abi/x86_64-syscalls.txt");

fn number(name: &str) -> u64 {
    let row = TABLE.lines().find(|l| l.split(' ').nth(1) == Some(name));
    row.and_then(|l| l.split(' ').next()?.parse().ok()).unwrap_or_else(|| panic!("{name}"))
}

fn answers(names: &[&str], code: i64) {
    for name in names {
        let (got, why) = decided(number(name)).unwrap_or_else(|| panic!("{name} is not decided"));
        assert_eq!(got, code, "{name}");
        assert_eq!(why.split(':').next(), Some(*name), "the reason starts with the name");
    }
}

#[test]
fn system_v_ipc_and_posix_queues_answer_as_a_linux_built_without_them() {
    answers(&["shmget", "shmat", "shmctl", "shmdt"], ENOSYS);
    answers(&["semget", "semop", "semctl", "semtimedop"], ENOSYS);
    answers(&["msgget", "msgsnd", "msgrcv", "msgctl"], ENOSYS);
    let queues = ["mq_open", "mq_unlink", "mq_timedsend", "mq_timedreceive", "mq_notify"];
    answers(&queues, ENOSYS);
    answers(&["mq_getsetattr"], ENOSYS);
}

#[test]
fn a_feature_left_out_answers_enosys() {
    answers(&["kcmp", "seccomp", "memfd_secret"], ENOSYS);
    answers(&["set_thread_area", "get_thread_area"], ENOSYS);
}

#[test]
fn a_call_newer_than_the_release_uname_names_answers_enosys() {
    let names = include_str!("../../../capsule_linux/src/linux/file/system/declared/names.rs");
    assert!(names.contains("RELEASE: &[u8] = b\"6.1.0\""), "the release the reasons name");
    answers(&["cachestat", "statmount", "listmount"], ENOSYS);
    answers(&["lsm_get_self_attr", "lsm_set_self_attr", "lsm_list_modules"], ENOSYS);
}

#[test]
fn the_mount_quota_and_descriptor_calls_answer_eperm() {
    answers(&["open_tree", "fsconfig", "mount_setattr"], EPERM);
    answers(&["quotactl_fd", "pidfd_getfd"], EPERM);
}

#[test]
fn the_last_unserved_calls_are_refused_as_decisions() {
    answers(&["splice", "tee", "vmsplice", "remap_file_pages"], ENOSYS);
    answers(&["process_mrelease"], EPERM);
}

#[test]
fn the_older_refusals_still_answer_what_they_did() {
    answers(&["ptrace", "mount", "reboot", "bpf"], EPERM);
    answers(&["io_uring_setup", "uselib", "vserver", "landlock_add_rule"], ENOSYS);
}

#[test]
fn a_served_call_and_an_unknown_number_are_not_decided() {
    for name in ["read", "futex", "futex_waitv", "move_pages", "adjtimex", "clock_adjtime"] {
        assert_eq!(decided(number(name)), None, "{name}");
    }
    assert_eq!(decided(100_000), None);
}

#[test]
fn every_row_names_the_call_of_its_number_and_no_number_twice() {
    let rows: Vec<&str> = [
        include_str!("../../../capsule_linux/src/linux/serve/refused_own.rs"),
        include_str!("../../../capsule_linux/src/linux/serve/refused_gone.rs"),
        include_str!("../../../capsule_linux/src/linux/serve/refused_absent.rs"),
    ]
    .iter()
    .flat_map(|t| t.lines().map(str::trim).filter(|l| l.starts_with('(') && l.contains(", \"")))
    .collect();
    let mut seen = std::collections::BTreeSet::new();
    for row in &rows {
        let n: u64 = row[1..row.find(',').expect(row)].parse().expect(row);
        let name = row.split('"').nth(1).and_then(|w| w.split(':').next()).expect(row);
        assert_eq!(number(name), n, "{row}");
        assert!(seen.insert(n), "{n} is refused twice");
        assert!(decided(n).is_some(), "{row}");
    }
    assert_eq!(rows.len(), 117);
}
