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

use nonos_attest_path::{encode_v4, Kind};

use super::check::check_v4;
use super::prove8::proof8;
use super::witness::words;
use crate::derive::{key, EnrollKey};

/// The v4 trailer for one enrolled slot: its v3 `path` and a format 8 STARK
/// proof of the same slot, checked by the gates' verifier before it is
/// returned.
pub fn prove_v4(root: &[u8; 32], kind: Kind, ctx: &[u8], path: &[u8]) -> Result<Vec<u8>, String> {
    prove_v4_with(key(), root, kind, ctx, path)
}

/// `prove_v4` under a given enroll key: the self-test two-key check.
pub fn prove_v4_with(
    k: &EnrollKey,
    root: &[u8; 32],
    kind: Kind,
    ctx: &[u8],
    path: &[u8],
) -> Result<Vec<u8>, String> {
    let root_words = words(root).ok_or("root is not four canonical words")?;
    // The statement is the nine words of the gate, so prover and gates cannot
    // disagree on it; a path that does not fold to `root` has no trace.
    let gate = nox_verify::attest::words(root_words, ctx, kind as u64).ok_or("no gate words")?;
    let entropy = k.blinding(&format(), root, kind as u8, ctx, path, 0);
    let proof = proof8(&gate, path, &entropy)?;
    let t = encode_v4(kind, path, &proof).ok_or("proof does not fit a v4 trailer")?;
    check_v4(root, kind, ctx, &t)?;
    Ok(t)
}

/// The prover format and parameter set, bound into every blinding: the tag
/// "format8" and the transcript identity of the set (`Params::identity`), so no
/// two formats or parameter sets share a blinding for an equal witness.
pub fn format() -> Vec<u8> {
    [&b"format8"[..], &stark8::stark::FORMAT8.identity()].concat()
}
