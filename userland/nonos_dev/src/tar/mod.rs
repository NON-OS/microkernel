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
//! The app sources as a POSIX ustar stream, the input `nonos dev build`
//! gives its run: regular files only, each named by its path in the app
//! folder, mode 0644, owned by no one and dated 0, so the same sources make
//! the same bytes; then the two zero blocks that end an archive. A name too
//! long, absolute, or climbing with `..` is refused (fields.rs).

mod fields;

use alloc::vec::Vec;
use fields::{octal, split};

const BLOCK: usize = 512;
const NAME: usize = 100;
const PREFIX: usize = 155;
/// The 11 octal digits of the largest size ustar hold.
const SIZE_MAX: u64 = 0o777_7777_7777;

/// Why a file cannot go into the archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TarRefused {
    /// Empty, absolute, holding an empty, `.` or `..` part, or too long.
    Name,
    /// Past the size field of what ustar holds.
    Size,
}

/// `files` (path, bytes) as one archive, in the order given.
pub fn tar(files: &[(&str, &[u8])]) -> Result<Vec<u8>, TarRefused> {
    let mut out = Vec::new();
    for (path, bytes) in files {
        out.extend_from_slice(&header(path, bytes.len() as u64)?);
        out.extend_from_slice(bytes);
        out.resize(out.len().next_multiple_of(BLOCK), 0);
    }
    out.resize(out.len() + 2 * BLOCK, 0);
    Ok(out)
}

fn header(path: &str, size: u64) -> Result<[u8; BLOCK], TarRefused> {
    let (prefix, name) = split(path)?;
    if size > SIZE_MAX {
        return Err(TarRefused::Size);
    }
    let mut h = [0u8; BLOCK];
    h[..name.len()].copy_from_slice(name.as_bytes());
    octal(&mut h[100..108], 0o644);
    octal(&mut h[108..116], 0);
    octal(&mut h[116..124], 0);
    octal(&mut h[124..136], size);
    octal(&mut h[136..148], 0);
    h[148..156].fill(b' ');
    h[156] = b'0';
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    h[345..345 + prefix.len()].copy_from_slice(prefix.as_bytes());
    let sum: u64 = h.iter().map(|&b| u64::from(b)).sum();
    octal(&mut h[148..155], sum);
    h[155] = b' ';
    Ok(h)
}
