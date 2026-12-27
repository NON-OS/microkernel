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

//! What this boot proved, judged from one sample of what the kernel holds.
//! Pure: every rule, and that none of them can turn green on its own, is
//! proven on the host (attest_doc_proofs).

pub mod answers;
pub mod board;
pub mod chain;
pub mod document;
pub mod facts;
pub mod guide;
pub mod machine;
pub mod programs;
pub mod share;
pub mod signed;
pub mod state;
pub mod step;
pub mod text;
pub mod verdict;

pub use board::{board, Board};
