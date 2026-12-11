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
//! Parts out of order, missing, cut short or miscounted are refused when
//! they are joined.

use super::split::{join, parts};
use crate::build::{gguf, Meta};
use crate::tiny::{model, pieces};
use tide_engine::gguf::{Gguf, GgufError};

#[test]
fn bad_parts_are_refused() {
    let p = parts("qwen3");
    let bad = GgufError::Malformed;
    assert_eq!(join(&[p[0].clone(), p[2].clone(), p[1].clone()]).err(), Some(bad), "order");
    assert_eq!(join(&p[..2]).err(), Some(bad), "missing");
    assert_eq!(
        join(&[p[0].clone(), p[1].clone(), p[2].clone(), p[2].clone()]).err(),
        Some(bad),
        "extra"
    );
    assert!(join(&p[1..]).is_err(), "no first part");
    let cut: Vec<(Gguf, u64)> =
        p.iter().map(|b| (Gguf::parse(b).unwrap(), b.len() as u64 - 1)).collect();
    assert_eq!(Gguf::join(cut).err(), Some(bad), "cut short");
    let (mut meta, ts) = pieces("qwen3", 11);
    meta.extend([
        ("split.no", Meta::U32(0)),
        ("split.count", Meta::U32(1)),
        ("split.tensors.count", Meta::U32(1)),
    ]);
    assert_eq!(join(&[gguf(&meta, &ts)]).err(), Some(bad), "miscounted");
    let whole = model("qwen3", 11);
    assert_eq!(
        join(&[whole]).map(|g| g.part_count()).ok(),
        Some(Ok(1)),
        "a whole file is one part"
    );
}
