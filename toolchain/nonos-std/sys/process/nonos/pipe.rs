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

//! A pipe to or from a child: its kind, how one is made, and its close.

use crate::mem;

use super::calls::{N_MK_PROC_ERROR, N_MK_PROC_OUTPUT};
use super::process::close_input;

pub struct ChildPipe {
    pub(super) kind: PipeKind,
}

pub(super) enum PipeKind {
    Input {
        pid: u32,
    },
    /// The stdout (MkProcOutput) or stderr (MkProcError) of a child: `call` reads
    /// one queued message into `buf`.
    Output {
        pid: u32,
        call: i64,
        buf: Vec<u8>,
        at: usize,
        done: bool,
    },
    Empty,
}

/// What one look at an output pipe found.
pub(super) enum Fill {
    /// Bytes are buffered to be read.
    Ready,
    /// The stream has ended: the child is gone and nothing is left.
    Done,
    /// Nothing yet, and the child still runs.
    Pending,
}

impl ChildPipe {
    pub(super) fn input(pid: u32) -> ChildPipe {
        ChildPipe { kind: PipeKind::Input { pid } }
    }

    pub(super) fn output(pid: u32) -> ChildPipe {
        ChildPipe {
            kind: PipeKind::Output {
                pid,
                call: N_MK_PROC_OUTPUT,
                buf: Vec::new(),
                at: 0,
                done: false,
            },
        }
    }

    /// The stdout or stderr of a child, read here; not its stdin.
    pub(super) fn is_output(&self) -> bool {
        matches!(self.kind, PipeKind::Output { .. })
    }

    pub(super) fn error(pid: u32) -> ChildPipe {
        ChildPipe {
            kind: PipeKind::Output {
                pid,
                call: N_MK_PROC_ERROR,
                buf: Vec::new(),
                at: 0,
                done: false,
            },
        }
    }
}

impl Drop for ChildPipe {
    fn drop(&mut self) {
        if let PipeKind::Input { pid } = mem::replace(&mut self.kind, PipeKind::Empty) {
            close_input(pid);
        }
    }
}
