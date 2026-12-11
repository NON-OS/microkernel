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
//! One expert rows within the three tensors of a mixture.

use super::{Experts, Ffn, TensorRef};

impl Experts {
    /// Expert `e` gate, up and down rows, each a tensor of its own.
    pub fn of(&self, ffn: &Ffn, e: usize, n_embd: usize) -> Option<[TensorRef; 3]> {
        match ffn {
            Ffn::Moe { gate, up, down, .. } => Some([
                gate.row_range(e * self.n_ff, self.n_ff),
                up.row_range(e * self.n_ff, self.n_ff),
                down.row_range(e * n_embd, n_embd),
            ]),
            Ffn::Dense { .. } => None,
        }
    }
}
