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

//! execveat, held to its source: the EXEC grant before anything is read,
//! the flags read as fchmodat2 reads them (perms_target_tests holds that
//! table), and each target mapped to the errno Linux gives.

const EXEC_AT: &str = include_str!("../../../capsule_linux/src/linux/call/spawn/exec_at.rs");
const TARGET: &str = include_str!("../../../capsule_linux/src/linux/file/meta/exec_target.rs");
const EXEC: &str = include_str!("../../../capsule_linux/src/linux/call/spawn/exec.rs");
const DISPATCH: &str = include_str!("../../../capsule_linux/src/linux/serve/dispatch.rs");
const NR: &str = include_str!("../../../capsule_linux/src/linux/abi/nr.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("no {needle}"))
}

#[test]
fn it_is_the_linux_number_and_runs_on_the_calling_thread() {
    assert!(NR.contains("pub const EXECVEAT: u64 = 322;"));
    assert!(DISPATCH.contains("nr::EXECVEAT => crate::linux::call::execveat(guest, frame.pid, a),"));
}

#[test]
fn the_grant_is_asked_before_the_name_is_read() {
    assert!(at(EXEC_AT, "refused(guest, \"execveat\")") < at(EXEC_AT, "exec_target("));
    assert!(at(EXEC, "refused(guest, \"execve\")") < at(EXEC, "name_of(guest, path)"));
}

#[test]
fn execve_and_execveat_run_the_name_through_one_path() {
    assert!(EXEC_AT.contains("Ok(name) => exec_named(guest, pid, &name, a[2], a[3]),"));
    assert!(EXEC.contains("Ok(name) => exec_named(guest, pid, &name, argv, envp),"));
    assert!(EXEC_AT.contains("exec_target(guest, a[0], a[1], a[4])"), "dirfd, path, flags");
}

#[test]
fn each_target_has_the_linux_errno() {
    for line in [
        "Err(Refusal::Invalid) => Err(errno::EINVAL),",
        "Err(Refusal::Missing) => Err(errno::ENOENT),",
        "Ok(Target::Descriptor) if dirfd == AT_FDCWD => Err(errno::EACCES),",
        "Some(f) if f.kind == Kind::File => Ok(f.path.clone()),",
        "Some(_) => Err(errno::EACCES),",
        "None => Err(errno::EBADF),",
        "full if !follow && is_link(guest, &full) => Err(errno::ELOOP),",
    ] {
        assert!(TARGET.contains(line), "{line}");
    }
}
