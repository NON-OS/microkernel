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
//! NRC v1, the NONOS receipt chain (abi/receipt_chain.md, laid out in
//! abi/receipt_chain.toml): how a program came to run on a machine, from
//! the sealed tests a person approved to the TPM quote of the machine that
//! ran it. The codec for its seven links, the BLAKE3 chain over them, and a
//! the attachments of proof bundle. Each refusal of §2 has its own error.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod body;
mod build_shape;
mod bundle;
mod chain;
mod consts;
mod error;
mod frame;
mod link;
mod quoted;
mod read;
mod receipt;
mod values;
mod write;

pub use body::EVENT_BODY_LEN;
pub use body::{Admission, Build, Commit, Outcome, Proofs, Quote, Results, Source, Tests};
pub use build_shape::{build_shape, BuildValues, BUILD_TARGET, KIND_LOCAL};
pub use bundle::{attachment_head, split_attachments, Attachments, Bundle, File, Kind, Raw, KINDS};
pub use chain::{genesis, step, Chain};
pub use consts::*;
pub use error::{Error, Place};
pub use frame::{header_bytes, link_head, split, Frame, RawLink};
pub use link::{Link, LINKS};
pub use quoted::{emptied, quoted, MAX_PUBLISH_DOC};
pub use receipt::Receipt;
pub use values::{Author, Origin, Verdict};
