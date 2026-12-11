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

//! Signing the header of a packed image with the two keys of a trust anchor, read from
//! the seed files nonos-sign writes ("NONOSSK1", the algorithm, a big-endian
//! length, the key): an ed25519 seed (0x01, 32 bytes) and an ML-DSA-65
//! secret key (0x03). The development image signs its toolchain drive with
//! the throwaway anchor of its copy; a release drive is signed only in the
//! release ceremony, never by this tool on a build machine.

use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use nonos_pkg_drive::layout::HEADER_BYTES;
use nonos_pkg_drive::pack::sign::sign;

const MAGIC: &[u8; 8] = b"NONOSSK1";
const ED25519: u8 = 0x01;
const MLDSA65: u8 = 0x03;

/// The key bytes of a seed file of algorithm `alg`.
pub fn seed(path: &Path, alg: u8, len: usize) -> Result<Vec<u8>, String> {
    let raw = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let shaped = raw.len() == 11 + len
        && &raw[..8] == MAGIC
        && raw[8] == alg
        && usize::from(u16::from_be_bytes([raw[9], raw[10]])) == len;
    if !shaped {
        return Err(format!("{}: not a seed file of algorithm {alg:#04x} with {len} key bytes", path.display()));
    }
    Ok(raw[11..].to_vec())
}

/// Signs the header of the image at `image` with both keys.
pub fn sign_image(image: &Path, ed_seed: &Path, ml_seed: &Path) -> Result<(), String> {
    let ed: [u8; 32] = seed(ed_seed, ED25519, 32)?.try_into().map_err(|_| "ed25519 seed".to_string())?;
    let ml = seed(ml_seed, MLDSA65, nonos_mldsa65::SECRET_LEN)?;
    let ml = nonos_mldsa65::SecretKey::from_bytes(ml.as_slice().try_into().map_err(|_| "ML-DSA-65 key".to_string())?);
    let ed = nonos_ed25519::KeyPair::from_seed(ed);
    let err = |e: std::io::Error| format!("{}: {e}", image.display());
    let mut f = OpenOptions::new().read(true).write(true).open(image).map_err(err)?;
    let mut block = vec![0u8; HEADER_BYTES];
    f.read_exact(&mut block).map_err(err)?;
    let mut urandom = fs::File::open("/dev/urandom").map_err(|e| format!("/dev/urandom: {e}"))?;
    let mut rand = |out: &mut [u8]| urandom.read_exact(out).is_ok();
    sign(&mut block, &ed, &ml, &mut rand).map_err(|e| format!("ML-DSA-65 signing: {e:?}"))?;
    f.seek(SeekFrom::Start(0)).map_err(err)?;
    f.write_all(&block).map_err(err)
}
