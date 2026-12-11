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
//! Q4_0, Q5_1, Q5_K and IQ4_NL rows meet a batch of activations one at a time, and
//! every class gives each the bits it gives alone.

use crate::rng::Rng;
use tide_engine::quant::{Act, GgmlType};

#[test]
fn the_new_rows_meet_activations_one_at_a_time() {
    let x = Rng(33).floats(64, 1.0);
    for ty in [GgmlType::Q4_0, GgmlType::Q5_1, GgmlType::Q5K, GgmlType::IQ4NL] {
        let acts = [Act::quantize(ty, &x[..ty.block().0.min(64)])];
        assert!(Act::rows(&acts).is_none(), "{ty:?}: no class batches it");
    }
}
