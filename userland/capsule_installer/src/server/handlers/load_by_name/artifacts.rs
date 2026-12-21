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

//! The four store artifacts a load by name reads, and the load request over them.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::read_file;
use nonos_libc::slice::spawn::Signed;

// A capsule ELF can be several MB, so the caller sends only the name and the
// blobs are read here from the store, one file at a time, never over IPC.
// The bound of a launcher alone; any other sender reads under the length vfs
// gave (open.rs), so the two stay apart when this one is raised.
pub(super) const MAX_ARTIFACT: u32 = 16 * 1024 * 1024;

/// The four store files of a name, in the order `Signed` takes them.
pub(super) const EXTS: [&[u8]; 4] =
    [b".elf", b".nonos_id_cert.bin", b".manifest.bin", b".zk_trailer.bin"];

pub(super) struct Artifacts {
    elf: Vec<u8>,
    cert: Vec<u8>,
    pub(super) manifest: Vec<u8>,
    trailer: Vec<u8>,
}

impl Artifacts {
    /// `/capsules/<name>.{elf,nonos_id_cert.bin,manifest.bin,zk_trailer.bin}`, all four read.
    pub(super) fn read(pid: u32, name: &[u8]) -> Option<Self> {
        Self::read_within(pid, name, [MAX_ARTIFACT; 4])
    }

    /// The four files, each refused when it holds more than its `most` bytes.
    pub(super) fn read_within(pid: u32, name: &[u8], most: [u32; 4]) -> Option<Self> {
        let (Ok(elf), Ok(cert), Ok(manifest), Ok(trailer)) = (
            read_artifact(pid, name, EXTS[0], most[0]),
            read_artifact(pid, name, EXTS[1], most[1]),
            read_artifact(pid, name, EXTS[2], most[2]),
            read_artifact(pid, name, EXTS[3], most[3]),
        ) else {
            return None;
        };
        Some(Self { elf, cert, manifest, trailer })
    }

    /// The four files as the slices `capsule_load` reads.
    pub(super) fn signed(&self) -> Signed<'_> {
        Signed {
            elf: &self.elf,
            cert: &self.cert,
            manifest: &self.manifest,
            trailer: &self.trailer,
        }
    }
}

pub(super) fn path(name: &[u8], ext: &[u8]) -> Vec<u8> {
    [b"/capsules/".as_slice(), name, ext].concat()
}

fn read_artifact(pid: u32, name: &[u8], ext: &[u8], most: u32) -> Result<Vec<u8>, &'static str> {
    // One byte past the cap, so a longer file is refused here, never cut.
    let cap = most.checked_add(1).ok_or("artifact cap past u32")?;
    let blob = read_file(pid, &path(name, ext), cap)?;
    if blob.len() > most as usize {
        return Err("artifact larger than its cap");
    }
    Ok(blob)
}
