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
//! The tensors of a model found by name and checked against its shape: the
//! embedding, the output norm and projection, and those of every layer.

use super::{Config, LayerRefs, TensorRef};
use crate::gguf::{Gguf, GgufError};
use alloc::vec::Vec;

#[derive(Clone, Debug)]
pub struct ModelRefs {
    pub embd: TensorRef,
    pub out_norm: TensorRef,
    /// The output projection; the embedding itself when the file ties them.
    pub output: TensorRef,
    pub layers: Vec<LayerRefs>,
}

impl ModelRefs {
    pub fn read(g: &Gguf, c: &Config) -> Result<ModelRefs, GgufError> {
        let embd = TensorRef::find(g, b"token_embd.weight")?.shaped(c.n_embd, c.n_vocab)?;
        let output = match TensorRef::find(g, b"output.weight") {
            Ok(t) => t.shaped(c.n_embd, c.n_vocab)?,
            Err(GgufError::Missing) => embd,
            Err(e) => return Err(e),
        };
        let rope_freqs = match TensorRef::find(g, b"rope_freqs.weight") {
            Ok(t) => Some(t.shaped(c.n_rot / 2, 1)?),
            Err(GgufError::Missing) => None,
            Err(e) => return Err(e),
        };
        Ok(ModelRefs {
            embd,
            out_norm: TensorRef::find(g, b"output_norm.weight")?.shaped(c.n_embd, 1)?,
            output,
            layers: (0..c.n_layer)
                .map(|i| LayerRefs::read(g, c, i, rope_freqs))
                .collect::<Result<_, _>>()?,
        })
    }
}
