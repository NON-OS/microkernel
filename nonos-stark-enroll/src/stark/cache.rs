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

//! Proofs already made, by what they prove. A trailer is a function of the
//! enroll tool (its prover, verifier, parameters and STARKs pin), the enroll
//! key that blinds it, and the statement and witness: format, root, kind,
//! context and path. NONOS_PROOF_CACHE names a directory that keeps each one
//! under a keyed hash of all of those, so a rebuild, or another branch, that
//! asks for the same proof reads it back instead of proving it. A hit is
//! checked by the gates' verifier before it is used, like a fresh proof.

use std::path::PathBuf;
use std::sync::OnceLock;

use nonos_attest_path::Kind;

/// The entry for one proof, or None when no cache is configured.
pub fn entry(root: &[u8; 32], kind: Kind, ctx: &[u8], path: &[u8]) -> Option<PathBuf> {
    let dir = std::env::var_os("NONOS_PROOF_CACHE").filter(|d| !d.is_empty())?;
    let parts: [&[u8]; 6] = [tool(), &super::format(), root, &[kind as u8], ctx, path];
    // Keyed by the enroll key, so the name says nothing about the inputs to
    // anyone without it, and two keys never share an entry.
    let name = crate::derive::key().prf(TAG, &parts);
    let hex: String = name.iter().map(|b| format!("{b:02x}")).collect();
    Some(PathBuf::from(dir).join(&hex[..2]).join(hex))
}

const TAG: &str = "nonos-stark-enroll proof cache v1";

/// The bytes of the running tool, hashed once: a rebuilt prover or a moved
/// STARKs pin is a different tool, so it never reads the entries of another.
fn tool() -> &'static [u8] {
    static H: OnceLock<[u8; 32]> = OnceLock::new();
    H.get_or_init(|| {
        let exe = std::env::current_exe().and_then(std::fs::read).unwrap_or_default();
        *blake3::hash(&exe).as_bytes()
    })
}

pub fn load(at: &PathBuf) -> Option<Vec<u8>> {
    std::fs::read(at).ok()
}

/// Written whole under a temporary name and renamed, so a reader never sees
/// half an entry and two builds storing the same proof do not interleave.
pub fn store(at: &PathBuf, trailer: &[u8]) {
    let Some(dir) = at.parent() else { return };
    let tmp = at.with_extension(format!("tmp{}", std::process::id()));
    let ok = std::fs::create_dir_all(dir).is_ok() && std::fs::write(&tmp, trailer).is_ok();
    if !ok || std::fs::rename(&tmp, at).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}
