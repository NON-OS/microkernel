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

//! The refusals the kernel owes a local build's request, each one std
//! never makes: a tag for other caps or another image, Network minted, a
//! root that is relative, empty or not UTF-8, and consent withdrawn.

use super::request::{reap, spawn_local, tag};
use super::{CEILING, GRANT, MLCG, NETWORK, REVOKE, ROOT};
use crate::raw::{self, call4};

/// The refusals, each a request std never makes.
pub fn refusals(elf: &[u8]) -> Result<String, String> {
    let good = tag(elf, CEILING).map_err(|e| format!("MkLocalSign returned {e}"))?;
    let mut seen = Vec::new();
    let mut expect = |what: &str, rc: i64, want: i64| -> Result<(), String> {
        if rc == want {
            seen.push(what.to_string());
            Ok(())
        } else {
            reap(rc);
            Err(format!("{what} returned {rc}, not {want}"))
        }
    };
    // A tag names its caps: asking for others is no tag at all.
    expect(
        "other caps",
        spawn_local(elf, &good, CEILING & !(1 << 6), ROOT.as_bytes()),
        raw::EACCES,
    )?;
    // A tag names its image.
    let mut flipped = elf.to_vec();
    flipped[elf.len() / 2] ^= 1;
    expect("other image", spawn_local(&flipped, &good, CEILING, ROOT.as_bytes()), raw::EACCES)?;
    // No tag carries Network, so none can ask for it.
    expect("Network minted", tag(elf, CEILING | NETWORK).err().unwrap_or(0), raw::EPERM)?;
    // A root is an absolute path, in UTF-8.
    expect("relative root", spawn_local(elf, &good, CEILING, b"ws/crate"), raw::EINVAL)?;
    expect("no root", spawn_local(elf, &good, CEILING, b""), raw::EINVAL)?;
    expect("root not UTF-8", spawn_local(elf, &good, CEILING, b"/ws/\xff"), raw::EINVAL)?;
    // Consent withdrawn, the same tag proves nothing; given again, it does.
    call4(MLCG, REVOKE, 0, 0, 0);
    let after = spawn_local(elf, &good, CEILING, ROOT.as_bytes());
    let regrant = call4(MLCG, GRANT, [0u8; 32].as_mut_ptr() as u64, 0, 0);
    expect("consent withdrawn", after, raw::EACCES)?;
    if regrant < 0 {
        return Err(format!("MkLocalConsent grant again returned {regrant}"));
    }
    Ok(format!("refused: {}", seen.join(", ")))
}
