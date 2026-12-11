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

//! The highest `nsh-client-policy/1` serial this client has opened, kept
//! per policy key in the state directory, so an older file signed by the
//! same key is refused as a rollback. A kept serial that cannot be read is
//! a refusal, never a 0.

use super::hex::hex_of;
use alloc::format;
use alloc::string::String;
use std::path::PathBuf;

fn path(state: &str, anchor: &[u8; 32]) -> PathBuf {
    PathBuf::from(state).join(format!("{}.serial", hex_of(anchor)))
}

/// The kept serial, or 0 when none has been kept for this key.
pub fn kept(state: &str, anchor: &[u8; 32]) -> Result<u64, String> {
    let p = path(state, anchor);
    match std::fs::read(&p) {
        Ok(b) => match <[u8; 8]>::try_from(&b[..]) {
            Ok(le) => Ok(u64::from_le_bytes(le)),
            Err(_) => Err(format!("{}: not a kept serial", p.display())),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

/// Keeps `serial` when it is above the kept one: written beside, synced,
/// then renamed over, so a crash leaves the old serial or the new one.
pub fn keep(state: &str, anchor: &[u8; 32], serial: u64) -> Result<(), String> {
    use std::io::Write;
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    if serial <= kept(state, anchor)? {
        return Ok(());
    }
    let err = |e: std::io::Error| format!("{state}: {e}");
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(state).map_err(err)?;
    let (p, next) = (path(state, anchor), path(state, anchor).with_extension("next"));
    let mut o = std::fs::OpenOptions::new();
    let mut f = o.write(true).create(true).truncate(true).mode(0o600).open(&next).map_err(err)?;
    f.write_all(&serial.to_le_bytes()).and_then(|()| f.sync_all()).map_err(err)?;
    std::fs::rename(&next, &p).map_err(err)
}
