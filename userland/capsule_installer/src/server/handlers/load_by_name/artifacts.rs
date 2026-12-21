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

use super::mapped::Mapped;

// A capsule ELF can be several MB, so the caller sends only the name and the
// blobs are read here from the store, one file at a time, never over IPC.
// The bound of the image of a launcher, `ELF_MAX` of the kernel: a kernel
// feature reaches no capsule build, so the broker bound of 256 MiB (ADR 0004)
// waits for the flip of nonos-staged-load. Any other sender reads under the
// length vfs gave and `OPEN_BYTES_MAX` (open.rs).
pub(super) const MAX_ARTIFACT: u32 = 16 * 1024 * 1024;
/// The certificate and the manifest at most, `RECORD_MAX` of the kernel
/// (`capsule_load/bounds.rs`), which refuses a longer one anyway.
pub(super) const RECORD_MAX: u32 = 64 * 1024;
/// The trailer at most, `TRAILER_MAX` of the kernel.
pub(super) const TRAILER_MAX: u32 = 260 * 1024;
/// The caps of certificate, manifest and trailer, for every sender.
pub(super) const RECORDS: [u32; 3] = [RECORD_MAX, RECORD_MAX, TRAILER_MAX];

/// The four store files of a name, in the order `Signed` takes them.
pub(super) const EXTS: [&[u8]; 4] =
    [b".elf", b".nonos_id_cert.bin", b".manifest.bin", b".zk_trailer.bin"];

/// The image of a load: in the heap for a sender that is not a launcher,
/// at most `OPEN_BYTES_MAX`, in a mapping of its own for a launcher.
enum Image {
    Heap(Vec<u8>),
    Mapped(Mapped),
}

pub(super) struct Artifacts {
    elf: Image,
    cert: Vec<u8>,
    pub(super) manifest: Vec<u8>,
    trailer: Vec<u8>,
}

impl Artifacts {
    /// `/capsules/<name>.{elf,nonos_id_cert.bin,manifest.bin,zk_trailer.bin}`
    /// for a launcher, all four read: the image into a mapping, at most
    /// `MAX_ARTIFACT`, the others at most their kernel bounds.
    pub(super) fn read(pid: u32, name: &[u8]) -> Option<Self> {
        let elf = Mapped::read(pid, &path(name, EXTS[0]), MAX_ARTIFACT).ok()?;
        Self::with_records(pid, name, Image::Mapped(elf), RECORDS)
    }

    /// The four files, each refused when it holds more than its `most` bytes.
    pub(super) fn read_within(pid: u32, name: &[u8], most: [u32; 4]) -> Option<Self> {
        let elf = read_artifact(pid, name, EXTS[0], most[0]).ok()?;
        Self::with_records(pid, name, Image::Heap(elf), [most[1], most[2], most[3]])
    }

    fn with_records(pid: u32, name: &[u8], elf: Image, most: [u32; 3]) -> Option<Self> {
        let (Ok(cert), Ok(manifest), Ok(trailer)) = (
            read_artifact(pid, name, EXTS[1], most[0]),
            read_artifact(pid, name, EXTS[2], most[1]),
            read_artifact(pid, name, EXTS[3], most[2]),
        ) else {
            return None;
        };
        Some(Self { elf, cert, manifest, trailer })
    }

    /// The four files as the slices `capsule_load` reads.
    pub(super) fn signed(&self) -> Signed<'_> {
        let elf = match &self.elf {
            Image::Heap(bytes) => bytes.as_slice(),
            Image::Mapped(image) => image.bytes(),
        };
        Signed { elf, cert: &self.cert, manifest: &self.manifest, trailer: &self.trailer }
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
