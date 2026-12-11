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
//! A fitted model as a file: `tide.fitted.v1`, the SHA-256 of the full model,
//! then per layer a bitmap of the experts it keeps, expert e at bit e % 8
//! of byte e / 8. Its length follows from the shape of the model alone, and
//! its digest, the one receipts name, is SHA-256 of the file: so a host
//! lays it on the disk plan as it lays a model file, and engine.tide
//! imports it by digest and length as it imports those of a model, the kernel
//! checking the hash. The file needs no signature of its own: the full
//! the digest of model is in it.

use super::Fitted;
use alloc::vec;
use alloc::vec::Vec;
use nonos_hash::sha256;

const DOMAIN: &[u8] = b"tide.fitted.v1";

/// Why a fitted file is not a fitted model of this model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FittedError {
    /// Not the length a fitted file of the shape of the model has.
    Length,
    /// Not a fitted file, or a fit of another model.
    Model,
    /// An expert the model does not have.
    Expert,
    /// The bytes are not the fitted model the request named.
    Digest,
}

fn row(experts: usize) -> usize {
    experts.div_ceil(8)
}

impl Fitted {
    /// The length of a fitted file of `layers` layers of `experts` experts.
    pub fn file_len(layers: usize, experts: usize) -> usize {
        DOMAIN.len() + 32 + layers.saturating_mul(row(experts))
    }

    /// The file of this fit of the model `model_sha256`, whose layers have
    /// `experts` experts each.
    pub fn file(&self, model_sha256: &[u8; 32], experts: usize) -> Result<Vec<u8>, FittedError> {
        let mut out = vec![0u8; Fitted::file_len(self.keep.len(), experts)];
        out[..DOMAIN.len()].copy_from_slice(DOMAIN);
        out[DOMAIN.len()..DOMAIN.len() + 32].copy_from_slice(model_sha256);
        let bits = &mut out[DOMAIN.len() + 32..];
        for (l, kept) in self.keep.iter().enumerate() {
            for &e in kept {
                if e >= experts {
                    return Err(FittedError::Expert);
                }
                bits[l * row(experts) + e / 8] |= 1 << (e % 8);
            }
        }
        Ok(out)
    }

    /// The digest receipts name this fit by: SHA-256 of its file.
    pub fn digest(&self, model_sha256: &[u8; 32], experts: usize) -> Result<[u8; 32], FittedError> {
        Ok(sha256(&self.file(model_sha256, experts)?))
    }

    /// The fit in `bytes`, of the model `model_sha256` with `layers` layers
    /// of `experts` experts each, its experts ascending.
    pub fn from_file(
        bytes: &[u8],
        layers: usize,
        experts: usize,
        model_sha256: &[u8; 32],
    ) -> Result<Fitted, FittedError> {
        if bytes.len() != Fitted::file_len(layers, experts) {
            return Err(FittedError::Length);
        }
        let (head, bits) = bytes.split_at(DOMAIN.len() + 32);
        if &head[..DOMAIN.len()] != DOMAIN || &head[DOMAIN.len()..] != model_sha256 {
            return Err(FittedError::Model);
        }
        let mut keep = Vec::with_capacity(layers);
        for r in bits.chunks(row(experts).max(1)).take(layers) {
            let set = (0..r.len() * 8).filter(|e| r[e / 8] & (1 << (e % 8)) != 0);
            let kept: Vec<usize> = set.collect();
            if kept.last().is_some_and(|e| *e >= experts) {
                return Err(FittedError::Expert);
            }
            keep.push(kept);
        }
        keep.resize(layers, Vec::new());
        Ok(Fitted { keep })
    }

    /// As `from_file`, and the fit whose digest is `fitted_sha256`.
    pub fn named(
        bytes: &[u8],
        layers: usize,
        experts: usize,
        model_sha256: &[u8; 32],
        fitted_sha256: &[u8; 32],
    ) -> Result<Fitted, FittedError> {
        if sha256(bytes) != *fitted_sha256 {
            return Err(FittedError::Digest);
        }
        Fitted::from_file(bytes, layers, experts, model_sha256)
    }
}
