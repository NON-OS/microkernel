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

//! The line a development kernel gives for the end of each process, what
//! ended it and how (`end_said`): a program that ends without a word, by an
//! exit of 0, by a thread of its own, by a kill or by the kernel, is otherwise
//! seen only as gone. Pure, so the rule is held on the host (kernel_proofs).

use alloc::format;
use alloc::string::String;

/// Who was running when the process ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// The process itself, its leader thread.
    Itself,
    /// Another thread of its group.
    Thread(u32),
    /// Another process.
    Other(u32),
    /// No process: the kernel, from a tick or a reap.
    Kernel,
}

/// Who `current` is to the process `pid` of group `group` (0 or `pid` for a
/// leader); `current_group` is the group of `current`.
pub const fn by(pid: u32, group: u32, current: Option<u32>, current_group: u32) -> By {
    let lead = if group == 0 { pid } else { group };
    match current {
        None | Some(0) => By::Kernel,
        Some(c) if c == pid => By::Itself,
        Some(c) if c == lead || current_group == lead => By::Thread(c),
        Some(c) => By::Other(c),
    }
}

/// Whether the end of `pid` of group `group` is a process end, worth the
/// line: a leader, not a thread of a group.
pub const fn is_process(pid: u32, group: u32) -> bool {
    group == 0 || group == pid
}

/// The line for the end of `name` (`pid`) with `status`, `by_signal` as the
/// teardown was given it; `other` names the process of `By::Other`.
pub fn line(name: &str, pid: u32, status: i32, by_signal: bool, by: By, other: &str) -> String {
    let how = match (by_signal, by) {
        (false, By::Itself) => format!("exit {status}"),
        (false, By::Thread(t)) => format!("exit {status}, asked by its thread pid {t:#x}"),
        (false, By::Other(o)) => format!("status {status}, given by pid {o:#x} {other}"),
        (false, By::Kernel) => format!("status {status}, given by the kernel"),
        (true, by) if status > 128 => {
            let s = status - 128;
            match by {
                By::Itself => format!("signal {s}, a fault of its own or a kill it asked"),
                By::Thread(t) => format!("signal {s}, its group ended by its thread pid {t:#x}"),
                By::Other(o) => format!("signal {s}, killed by pid {o:#x} {other}"),
                By::Kernel => format!("signal {s}, by the kernel"),
            }
        }
        (true, _) => format!("status {status}, ended with its group"),
    };
    format!("[END] {name} pid {pid:#x}: {how}")
}
