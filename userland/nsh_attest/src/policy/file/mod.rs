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

//! `nsh-client-policy/1`: the client policy as one signed file
//! (docs/nsh/nsh-v1-client-policy.md). A fleet operator signs it with a
//! policy key whose key id each client pins once, out of band. It carries
//! everything the client trusts about the fleet: the enrolment
//! authorities, the accepted releases, the withdrawn enrolments, and the
//! hosts by name with their addresses. A client that holds it needs no
//! other file, makes no DNS query, and stores no host key: a host is known
//! by its enrolment and its attestation, never by a key seen before.

mod encode;
mod item;
mod parse;
mod verify;

pub use encode::{encode_body, Contents};
pub use item::{Addr, Host};
pub use verify::{open, FileError, Opened};

/// The four bytes every file starts with.
pub const MAGIC: &[u8; 4] = b"NSHC";
/// The one format version this reader takes.
pub const VERSION: u16 = 1;
/// Most hosts one file names.
pub const MAX_HOSTS: usize = 1024;
/// Most addresses one host has.
pub const MAX_ADDRS: usize = 8;
/// Most bytes of a release version.
pub const MAX_VERSION_LEN: usize = 32;
