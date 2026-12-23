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

//! Where a tools copy is: the order of its steps (copy.rs), and how far it
//! reports it got.

use super::error::ToolsError;

/// The most MkToolchainRead answers in one call.
pub(super) const STREAM: usize = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Clear,
    Body {
        b: usize,
        offset: u64,
    },
    Hashes {
        b: usize,
    },
    CheckBody {
        b: usize,
        offset: u64,
    },
    CheckHashes {
        b: usize,
    },
    ListTail,
    ListHead,
    CheckList,
    Done,
    /// The copy stopped here, for good.
    Failed(ToolsError),
}

/// How far a copy got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolsProgress {
    /// Body bytes written and read back so far, of `total`.
    Copying {
        done: u64,
        total: u64,
    },
    Done,
}
