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
//! NEVL, the NONOS event log (abi/event_log.md): one append-only,
//! SHA-256-chained record of what happened on a machine, which the city
//! draws, the flight recorder rewinds and replays, and a jury checks.

#![no_std]

extern crate alloc;

mod after;
pub mod body;
mod bytes;
mod chain;
mod checker;
mod decode;
mod encode;
mod error;
mod event;
mod header;
mod kind;
mod limits;
mod reader;
mod record;
mod resume;
mod writer;

pub use after::{records_after, After};
pub use body::*;
pub use chain::{Chain, CHAIN_DOMAIN};
pub use checker::Checker;
pub use error::LogError;
pub use event::Event;
pub use header::{LogHeader, HEADER_LEN, MAGIC, VERSION};
pub use kind::{source_of, Kind, Source, KINDS};
pub use limits::{MAX_BODY, MAX_TEXT};
pub use reader::{LogReader, Record};
pub use record::{RecordHead, RECORD_HEAD_LEN};
pub use writer::{LogWriter, SEAL_EVERY};
