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
//! A fitted model as a file: per layer, the count of experts it keeps and
//! each kept expert, as u32 LE, the bytes its digest hashes after the full
//! those of model. A host that profiled a workload writes it; an engine reads it
//! back and serves it only when the bytes give the digest the request
//! named, so the file needs no signature of its own: the digest is the
//! name, and the digest of the full model is in it.

use super::Fitted;
use alloc::vec::Vec;

/// Why a fitted file is not a fitted model of this model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FittedError {
    /// The bytes end inside a count or an expert, or run past the last layer.
    Length,
    /// The experts of a layer are not strictly ascending.
    Order,
    /// An expert the model does not have.
    Expert,
    /// The bytes are a fitted model, but not the one the request named.
    Digest,
}

impl Fitted {
    /// The bytes of the file: the body the digest hashes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for k in &self.keep {
            out.extend_from_slice(&(k.len() as u32).to_le_bytes());
            k.iter().for_each(|e| out.extend_from_slice(&(*e as u32).to_le_bytes()));
        }
        out
    }

    /// The fitted model in `bytes`, for a model of `layers` layers of
    /// `experts` experts each, refused unless every layer is there, each
    /// ascending, each expert one the model has, and nothing follows.
    pub fn from_bytes(bytes: &[u8], layers: usize, experts: usize) -> Result<Fitted, FittedError> {
        let mut words = bytes.chunks(4);
        let mut next = || -> Result<usize, FittedError> {
            let w = words.next().ok_or(FittedError::Length)?;
            let w: [u8; 4] = w.try_into().map_err(|_| FittedError::Length)?;
            Ok(u32::from_le_bytes(w) as usize)
        };
        let mut keep = Vec::with_capacity(layers);
        for _ in 0..layers {
            let n = next()?;
            if n > experts {
                return Err(FittedError::Expert);
            }
            let mut kept: Vec<usize> = Vec::with_capacity(n);
            for _ in 0..n {
                let e = next()?;
                if e >= experts {
                    return Err(FittedError::Expert);
                }
                if kept.last().is_some_and(|p| *p >= e) {
                    return Err(FittedError::Order);
                }
                kept.push(e);
            }
            keep.push(kept);
        }
        if next().is_ok() {
            return Err(FittedError::Length);
        }
        Ok(Fitted { keep })
    }

    /// As `from_bytes`, and the fitted model of `model_sha256` named
    /// `fitted_sha256`.
    pub fn named(
        bytes: &[u8],
        layers: usize,
        experts: usize,
        model_sha256: &[u8; 32],
        fitted_sha256: &[u8; 32],
    ) -> Result<Fitted, FittedError> {
        let f = Fitted::from_bytes(bytes, layers, experts)?;
        if f.digest(model_sha256) != *fitted_sha256 {
            return Err(FittedError::Digest);
        }
        Ok(f)
    }
}
