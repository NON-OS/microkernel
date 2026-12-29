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
//! The engine ABI, version 1, as abi/engine.toml pins it: a 16-byte frame,
//! then the body of the call, then any token arrays its counts announce. Writers
//! fill a caller buffer and readers borrow one; nothing allocates, so the
//! engine, an agent and a verifier on a host all speak through this crate.

#![no_std]

mod body;
mod digest;
mod enums;
mod error;
mod frame;
mod handle;
mod message;
mod model;
mod moved;
mod op;
mod open_session;
mod reader;
mod receipt;
mod receipt_wire;
mod record;
mod replay;
mod request;
mod session;
mod status;
mod text;
mod tokens;
mod writer;

pub use body::Body;
pub use digest::{prefix_id, token_digest};
pub use enums::{CpuClass, EndState, KvBits, Mode, Priority};
pub use error::{errno, WireError};
pub use frame::{Frame, MAGIC, MAX_FRAME_BYTES, VERSION};
pub use handle::Handle;
pub use message::{read, write, write_failure, Message};
pub use model::{ModelInfo, OpenModel, ALLOW_FITTED};
pub use moved::{image_words, Arrive, Arrived, Image};
pub use op::Op;
pub use open_session::OpenSession;
pub use reader::{Reader, Tokens};
pub use receipt::{Receipt, RECEIPT_FORMAT};
pub use record::{RecordHead, RECORD_DOMAIN, RECORD_FORMAT};
pub use replay::{ReplayCall, ReplayVerdict};
pub use request::{Poll, Submit};
pub use session::{Prefix, PutPrefix, PutSource, SOURCE_TOKENS_MAX};
pub use status::Status;
pub use text::{pack_text, text_words, unpack_text, Ids, Text, TextTokens};
pub use tokens::TokensReply;
pub use writer::Writer;
