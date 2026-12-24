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
//! The registry of record kinds. The high byte of a kind is its source; the
//! numbers are frozen once published in abi/event_log.toml, and a reader
//! meeting a number it does not know keeps the record as `Unknown` rather
//! than refuse the log, so a newer producer never breaks an older city.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Source {
    Log = 0,
    Agent = 1,
    Test = 2,
    Kernel = 3,
    Engine = 4,
    Build = 5,
    Wallet = 6,
    Owner = 7,
    Peer = 8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Kind {
    Seal = 0x0001,
    Fork = 0x0002,
    TaskOpen = 0x0101,
    TaskClose = 0x0102,
    Edit = 0x0103,
    TestRun = 0x0201,
    TestSealed = 0x0202,
    Refusal = 0x0301,
    CapsuleStart = 0x0302,
    CapsuleExit = 0x0303,
    BoxRun = 0x0304,
    ComputeLoad = 0x0305,
    /// A box run of BOX REPORT v2, with the memory kind; `BoxRun` (v1) is
    /// read and never written.
    BoxRunV2 = 0x0306,
    EngineStats = 0x0401,
    EngineWave = 0x0402,
    EngineReplay = 0x0403,
    EngineAgent = 0x0404,
    BuildDone = 0x0501,
    Receipt = 0x0502,
    Wallet = 0x0601,
    Permission = 0x0701,
    SealedApproval = 0x0702,
    Command = 0x0703,
    PeerVisit = 0x0801,
    Message = 0x0802,
}

pub const KINDS: [Kind; 25] = [
    Kind::Seal,
    Kind::Fork,
    Kind::TaskOpen,
    Kind::TaskClose,
    Kind::Edit,
    Kind::TestRun,
    Kind::TestSealed,
    Kind::Refusal,
    Kind::CapsuleStart,
    Kind::CapsuleExit,
    Kind::BoxRun,
    Kind::ComputeLoad,
    Kind::BoxRunV2,
    Kind::EngineStats,
    Kind::EngineWave,
    Kind::EngineReplay,
    Kind::EngineAgent,
    Kind::BuildDone,
    Kind::Receipt,
    Kind::Wallet,
    Kind::Permission,
    Kind::SealedApproval,
    Kind::Command,
    Kind::PeerVisit,
    Kind::Message,
];

impl Kind {
    pub fn from_u16(v: u16) -> Option<Kind> {
        KINDS.iter().copied().find(|k| *k as u16 == v)
    }

    pub fn source(self) -> Source {
        source_of(self as u16).unwrap_or(Source::Log)
    }
}

pub fn source_of(kind: u16) -> Option<Source> {
    Some(match kind >> 8 {
        0 => Source::Log,
        1 => Source::Agent,
        2 => Source::Test,
        3 => Source::Kernel,
        4 => Source::Engine,
        5 => Source::Build,
        6 => Source::Wallet,
        7 => Source::Owner,
        8 => Source::Peer,
        _ => return None,
    })
}
