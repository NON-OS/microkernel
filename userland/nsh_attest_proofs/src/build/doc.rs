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

//! `NONOSATT` documents: version 6 as docs/nsh/nonosatt-v6.md lays it out,
//! version 5 without its release set, and versions 4 and 3 as the kernel encoded them before it.

mod bytes;

#[derive(Clone)]
pub struct Parts {
    pub version: u32,
    pub challenge: [u8; 32],
    pub root: [u8; 32],
    /// Written after `root` from version 6.
    pub set: [u8; 32],
    pub count: u32,
    pub flags: [u8; 3],
    pub grants: u32,
    pub identity: u32,
    pub pcrs: Vec<(u8, [u8; 32])>,
    pub log: Vec<u8>,
    pub attest: Vec<u8>,
    pub sig: Vec<u8>,
    pub ak: Vec<u8>,
}
