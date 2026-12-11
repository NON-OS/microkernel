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
//! The top experts of a profile are the most chosen, and uneven or out-of-range
//! keeps are refused.

use super::prune::pruned;
use crate::tiny::model;
use tide_engine::gguf::GgufError;
use tide_engine::tide::Profile;

#[test]
fn top_experts_and_refusals() {
    let mut p = Profile::new(3, 4);
    p.counts = vec![vec![5, 0, 9, 5], vec![0; 4], vec![1, 2, 2, 0]];
    assert_eq!(p.top(2).keep, vec![vec![0, 2], vec![], vec![1, 2]]);
    let full = model("qwen3moe", 11);
    assert_eq!(pruned(&full, &[vec![0, 1], vec![2]]).err(), Some(GgufError::Malformed), "uneven");
    assert_eq!(
        pruned(&full, &[vec![0, 4], vec![1, 2]]).err(),
        Some(GgufError::Malformed),
        "out of range"
    );
    assert_eq!(pruned(&full, &[vec![], vec![]]).err(), Some(GgufError::Malformed), "nothing kept");
}
