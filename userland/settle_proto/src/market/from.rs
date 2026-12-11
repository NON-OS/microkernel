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

//! Which contract a log came from, and the reader for each.

use super::{bond, jury, proof, settle, Record};

/// Which contract a log came from: a topic0 means one event only on the
/// contract that declares it, so the reader says whose log it read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum From {
    Bond,
    Settlement,
    Jury,
    ProofBounty,
}

impl Record {
    pub fn from_log(from: From, topics: &[[u8; 32]], data: &[u8]) -> Option<Record> {
        match from {
            From::Settlement => settle::read(topics, data),
            From::Jury => jury::read(topics, data),
            From::Bond => bond::read(topics, data),
            From::ProofBounty => proof::read(topics, data),
        }
    }
}
