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

//! A stick as the running kernel serves its tools partition to an
//! installer: each bundle listed by index in the order of the stick list,
//! read a MiB at most at a time, never short, refused past its body. A
//! test plants a refusal or a lie to see what the copy does with it.

use nonos_disk::{Listed, ToolsSource};
use nonos_toolchain_bundle::{write, Item, Kind, Mode, Record};

pub const EINVAL: i64 = -22;

pub struct Stick {
    pub files: Vec<(Vec<u8>, Record)>,
    /// Answer this errno to a read of this bundle at or past this offset.
    pub refuse: Option<(u64, u64, i64)>,
    /// Flip this byte of the body of this bundle in every answer.
    pub lie: Option<(u64, u64)>,
    /// Answer this errno to the listing at this index.
    pub list_fails: Option<(u64, i64)>,
}

/// A bundle holding one program of `len` bytes, each `fill`.
pub fn bundle(name: &str, len: usize, fill: u8) -> (Vec<u8>, Record) {
    let bytes = vec![fill; len];
    let dir = Item {
        path: "bin",
        kind: Kind::Directory,
        mode: Mode::Directory,
        bytes: &[],
        root: [0; 32],
    };
    let tool = Item {
        path: "bin/tool",
        kind: Kind::File,
        mode: Mode::Program,
        bytes: &bytes,
        root: [0; 32],
    };
    write(name, &[dir, tool]).expect("a bundle")
}

/// Three bundles, listed out of name order: one past two streams, one past
/// a chunk and one inside it.
pub fn stick() -> Stick {
    let files = vec![bundle("rust", 2_600_000, 1), bundle("go", 10, 2), bundle("llvm", 70_000, 3)];
    Stick { files, refuse: None, lie: None, list_fails: None }
}

pub fn field(record: &Record) -> [u8; 32] {
    let mut f = [0u8; 32];
    let name = record.name.as_str().as_bytes();
    f[..name.len()].copy_from_slice(name);
    f
}

impl Stick {
    pub fn records(&self) -> Vec<Record> {
        self.files.iter().map(|f| f.1).collect()
    }
}

impl ToolsSource for Stick {
    fn listed(&mut self, index: u64) -> Result<Option<Listed>, i64> {
        if let Some((_, errno)) = self.list_fails.filter(|l| l.0 == index) {
            return Err(errno);
        }
        let Some((_, r)) = self.files.get(index as usize) else { return Ok(None) };
        Ok(Some(Listed { name: field(r), root: r.root, body_len: r.body_len }))
    }

    fn read(&mut self, index: u64, offset: u64, out: &mut [u8]) -> Result<(), i64> {
        if let Some((_, _, errno)) =
            self.refuse.filter(|r| r.0 == index && offset + out.len() as u64 > r.1)
        {
            return Err(errno);
        }
        let (file, r) = self.files.get(index as usize).ok_or(EINVAL)?;
        let end = offset.checked_add(out.len() as u64).ok_or(EINVAL)?;
        if out.len() > 1 << 20 || end > r.body_len {
            return Err(EINVAL);
        }
        out.copy_from_slice(&file[offset as usize..end as usize]);
        if let Some((_, byte)) = self.lie.filter(|l| l.0 == index && (offset..end).contains(&l.1)) {
            out[(byte - offset) as usize] ^= 0x5A;
        }
        Ok(())
    }
}
