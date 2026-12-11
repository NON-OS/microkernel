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

//! The firmware manifest the installer writes beside the firmware it read
//! from the user macOS (docs/apple/firmware.md), and the check a
//! firmware file passes before anything is sent to a device: its name is
//! in the manifest, and its size and SHA-256 are the ones recorded there.
//!
//! The manifest is text, one record a line, fields split by one space:
//!
//! ```text
//! NONOS-FIRMWARE 1
//! macos <version> <build>
//! file <sha256, 64 lowercase hex> <size, decimal> <name>
//! ```
//!
//! Anything else is refused whole: another first line, a field out of
//! form, a name not of `[a-z0-9._-]` or longer than 64, a name twice, more
//! than 16 files, or a manifest over 4 KiB.

pub use super::firmware_manifest_types::*;
use super::firmware_manifest_types::{hex32, name_ok, word_ok};
const FIRST: &str = "NONOS-FIRMWARE 1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Manifest<'a> {
    /// The macOS version and build the files were read from.
    pub macos: (&'a str, &'a str),
    entries: [Option<Entry<'a>>; FILES_MAX],
}

impl<'a> Manifest<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Refused> {
        if bytes.len() > MANIFEST_MAX {
            return Err(Refused::Manifest(0));
        }
        let text = core::str::from_utf8(bytes).map_err(|_| Refused::Manifest(0))?;
        let mut lines = text.split_terminator('\n').enumerate().map(|(i, l)| (i + 1, l));
        if lines.next().map(|l| l.1) != Some(FIRST) {
            return Err(Refused::Manifest(1));
        }
        let (at, macos) = lines.next().ok_or(Refused::Manifest(2))?;
        let mut m = macos.split(' ');
        let macos = match (m.next(), m.next(), m.next(), m.next()) {
            (Some("macos"), Some(v), Some(b), None) if word_ok(v) && word_ok(b) => (v, b),
            _ => return Err(Refused::Manifest(at)),
        };
        let mut out = Manifest { macos, entries: [None; FILES_MAX] };
        for (n, (at, line)) in lines.enumerate() {
            let mut f = line.split(' ');
            let e = match (f.next(), f.next(), f.next(), f.next(), f.next()) {
                (Some("file"), Some(h), Some(s), Some(name), None) => Entry {
                    sha256: hex32(h).ok_or(Refused::Manifest(at))?,
                    size: s
                        .parse()
                        .ok()
                        .filter(|_| s.bytes().all(|c| c.is_ascii_digit()))
                        .ok_or(Refused::Manifest(at))?,
                    name,
                },
                _ => return Err(Refused::Manifest(at)),
            };
            if !name_ok(e.name) || out.entry(e.name).is_some() {
                return Err(Refused::Manifest(at));
            }
            *out.entries.get_mut(n).ok_or(Refused::Manifest(at))? = Some(e);
        }
        Ok(out)
    }

    pub fn entry(&self, name: &str) -> Option<Entry<'a>> {
        self.entries.iter().flatten().find(|e| e.name == name).copied()
    }

    /// `bytes` may go to a device as the file `name`: listed, of the size
    /// and SHA-256 recorded. `sha256` is that of the kernel.
    pub fn check(
        &self,
        name: &str,
        bytes: &[u8],
        sha256: impl Fn(&[u8]) -> [u8; 32],
    ) -> Result<(), Refused> {
        let e = self.entry(name).ok_or(Refused::NotListed)?;
        let got = bytes.len() as u64;
        if got != e.size {
            return Err(Refused::Size { want: e.size, got });
        }
        if sha256(bytes) != e.sha256 {
            return Err(Refused::Hash);
        }
        Ok(())
    }
}
