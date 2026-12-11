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

//! Reading, proving and placing the interpreter of a program.

use alloc::vec::Vec;

use crate::linux::file::{key, store_read, visible};
use crate::linux::guest::{Guest, INTERP_BASE};

use super::load::load_at;
use super::loaded::LoadError;

/// The largest image that will be read out of the store.
const MAX_IMAGE: u32 = crate::linux::program_max::PROGRAM_MAX;

/// Where the entry point of the interpreter ended up.
pub(super) fn place(guest: &mut Guest, path: &[u8]) -> Result<u64, LoadError> {
    // Confined by `visible`, and followed through the links of the guest: Debian
    // names its loader by /lib64, a link into /usr. The loader is proved by
    // the path it resolves to, those of never the link.
    let at = guest.links.follow(visible(b"/", path), true);
    // `raw` is the Vec of this call, which no guest maps and no other thread
    // is handed, never written after the proof: load_at maps the bytes
    // attest::verify proved.
    let raw: Vec<u8> = store_read(&key(&at), MAX_IMAGE).map_err(|_| LoadError::Interp)?;
    if let Err(why) = crate::linux::attest::verify(&at, &raw) {
        // Which interpreter, and whether its proof was missing or refused.
        let mut line = alloc::vec::Vec::from(&b"[LINUX] interpreter "[..]);
        line.extend_from_slice(&at);
        line.extend_from_slice(b": ");
        line.extend_from_slice(why.as_bytes());
        line.push(b'\n');
        let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
        return Err(LoadError::Unproven);
    }
    let ld = load_at(guest, &raw, INTERP_BASE).map_err(|_| LoadError::Interp)?;
    Ok(ld.entry)
}
