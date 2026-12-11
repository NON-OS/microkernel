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
//! The experts of one row from its router logits, as llama.cpp chooses them.
//! Softmax models (Qwen3, DeepSeek-V2) rank experts by probability.
//! Sigmoid models (DeepSeek-V3) rank by the sigmoid of each expert plus its bias.
//! With groups, only the best groups compete, a group scored by the sum of
//! its two best biased scores. Either way the weights come from the
//! unbiased probabilities. Among equals the lower index comes first.

use crate::model::Experts;
use alloc::vec::Vec;

/// The smallest sum the weights are divided by, as llama.cpp clamps it.
const MIN_SUM: f32 = 6.103_515_6e-5;

/// Indices `0..n` ordered by `score`, highest first, lower index first
/// among equals.
fn ranked(score: &[f32]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..score.len()).collect();
    order.sort_by(|a, b| score[*b].total_cmp(&score[*a]).then(a.cmp(b)));
    order
}

/// `sel` with every expert outside the best `m.groups_used` groups set to
/// minus infinity.
fn keep_groups(m: &Experts, sel: &mut [f32]) {
    if m.groups <= 1 || m.groups_used >= m.groups {
        return;
    }
    let per = m.count / m.groups;
    let scores: Vec<f32> =
        sel.chunks_exact(per).map(|g| ranked(g).iter().take(2).map(|i| g[*i]).sum()).collect();
    let kept = &ranked(&scores)[..m.groups_used];
    for (g, run) in sel.chunks_exact_mut(per).enumerate() {
        if !kept.contains(&g) {
            run.fill(f32::NEG_INFINITY);
        }
    }
}

/// The chosen experts of the row and their weights, in the order chosen.
pub fn choose(m: &Experts, l: &[f32], bias: Option<&[f32]>) -> Vec<(usize, f32)> {
    let (score, prob): (Vec<f32>, Vec<f32>) = if m.sigmoid {
        let p: Vec<f32> = l.iter().map(|v| 1.0 / (1.0 + libm::expf(-v))).collect();
        let mut sel = p.clone();
        if let Some(b) = bias {
            sel.iter_mut().zip(b).for_each(|(s, b)| *s += b);
        }
        keep_groups(m, &mut sel);
        (sel, p)
    } else {
        let max = l.iter().fold(f32::NEG_INFINITY, |a, v| a.max(*v));
        let e: Vec<f32> = l.iter().map(|v| libm::expf(v - max)).collect();
        let total: f32 = e.iter().sum();
        let p = e.iter().map(|v| v / total).collect();
        (e, p)
    };
    let order = ranked(&score);
    let chosen = &order[..m.used];
    let sum: f32 = chosen.iter().map(|i| prob[*i]).sum();
    let weight = |p: f32| (if m.norm { p / sum.max(MIN_SUM) } else { p }) * m.scale;
    chosen.iter().map(|i| (*i, weight(prob[*i]))).collect()
}
