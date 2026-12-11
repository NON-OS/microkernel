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
//! Self-drafting (T21): the model with some of its layers skipped, run as
//! a draft of itself. The kept layers' weights are the model, so the
//! draft costs no file and no memory beyond its caches, and since a wave
//! of the whole model checks every proposal, skipping changes how many
//! waves a request takes, never its tokens.

use super::{Config, ModelRefs};
use alloc::vec::Vec;
use nonos_hash::sha256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkipError {
    /// No layer kept.
    Empty,
    /// The kept layers are not strictly ascending.
    Order,
    /// A kept layer past the model last.
    Range,
}

/// The configuration and tensors of the model keeping only the layers in
/// `keep`, in order: a model of `keep.len()` layers whose layer i is the
/// model layer `keep[i]`, so its caches hold rows for the kept layers
/// alone.
pub fn skipping(
    cfg: &Config,
    refs: &ModelRefs,
    keep: &[usize],
) -> Result<(Config, ModelRefs), SkipError> {
    if keep.is_empty() {
        return Err(SkipError::Empty);
    }
    if keep.windows(2).any(|w| w[0] >= w[1]) {
        return Err(SkipError::Order);
    }
    if keep.iter().any(|&l| l >= cfg.n_layer) {
        return Err(SkipError::Range);
    }
    let mut c = *cfg;
    c.n_layer = keep.len();
    c.dense_lead = keep.iter().filter(|&&l| l < cfg.dense_lead).count();
    let mut r = refs.clone();
    r.layers = keep.iter().map(|&l| refs.layers[l].clone()).collect::<Vec<_>>();
    Ok((c, r))
}

/// The digest a receipt names the self-draft by: SHA-256 of a domain, the
/// model digest, and each kept layer as a u32, little-endian.
pub fn self_draft_sha256(model_sha256: &[u8; 32], keep: &[usize]) -> [u8; 32] {
    let mut bytes = Vec::with_capacity(64 + 4 * keep.len());
    bytes.extend_from_slice(b"NONOS.tide.self-draft.v1");
    bytes.extend_from_slice(model_sha256);
    keep.iter().for_each(|&l| bytes.extend_from_slice(&(l as u32).to_le_bytes()));
    sha256(&bytes)
}
