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
//! The calls, numbered as abi/engine.toml [ops] numbers them.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Op {
    OpenModel = 1,
    CloseModel = 2,
    PutPrefix = 3,
    OpenSession = 4,
    Submit = 5,
    Poll = 6,
    Cancel = 7,
    Hibernate = 8,
    Resume = 9,
    CloseSession = 10,
    Receipt = 11,
    Status = 12,
    Record = 13,
    Replay = 14,
    PutSource = 15,
    Depart = 16,
    Arrive = 17,
    Tokenize = 18,
    Detokenize = 19,
}

impl Op {
    pub const ALL: [Op; 19] = [
        Op::OpenModel,
        Op::CloseModel,
        Op::PutPrefix,
        Op::OpenSession,
        Op::Submit,
        Op::Poll,
        Op::Cancel,
        Op::Hibernate,
        Op::Resume,
        Op::CloseSession,
        Op::Receipt,
        Op::Status,
        Op::Record,
        Op::Replay,
        Op::PutSource,
        Op::Depart,
        Op::Arrive,
        Op::Tokenize,
        Op::Detokenize,
    ];

    pub fn from_u16(v: u16) -> Option<Op> {
        Op::ALL.into_iter().find(|op| *op as u16 == v)
    }
}
