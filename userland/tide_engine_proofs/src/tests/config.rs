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
//! The shape read from metadata: an optional key absent takes llama.cpp
//! default, and one present as another type refuses the file rather than
//! falling back to the default.

use crate::build::{gguf, Meta};
use crate::tiny::{pieces, HEADS, HEAD_DIM};
use tide_engine::gguf::{Gguf, GgufError};
use tide_engine::model::Config;

fn read(meta: &[(&'static str, Meta)], ts: &[crate::build::Tensor]) -> Result<Config, GgufError> {
    let bytes = gguf(meta, ts);
    Config::read(&Gguf::parse(&bytes)?)
}

#[test]
fn optional_keys_default_only_when_absent() {
    let (meta, ts) = pieces("qwen3", 5);
    let cfg = read(&meta, &ts).unwrap();
    assert_eq!((cfg.head_dim, cfg.head_dim_v, cfg.n_rot), (HEAD_DIM as usize, 64, 64));
    let without =
        |key: &str| -> Vec<_> { meta.iter().filter(|(k, _)| !k.ends_with(key)).cloned().collect() };
    let cfg = read(&without(".attention.head_count_kv"), &ts).unwrap();
    assert_eq!(cfg.n_head_kv, HEADS as usize, "absent: as many KV heads as heads");
    let cfg = read(&without(".rope.freq_base"), &ts).unwrap();
    assert_eq!(cfg.rope_base, 10_000.0);
    for key in [".attention.head_count_kv", ".rope.freq_base", ".attention.key_length"] {
        let mut wrong = without(key);
        wrong.push((Box::leak(format!("qwen3{key}").into_boxed_str()), Meta::Str("eight")));
        assert_eq!(read(&wrong, &ts).err(), Some(GgufError::Malformed), "{key} as text");
    }
    let (mut wrong, ts) = pieces("qwen3moe", 5);
    assert!(read(&wrong, &ts).unwrap().experts.is_some_and(|x| x.norm), "absent: normalised");
    wrong.push(("qwen3moe.expert_weights_norm", Meta::U32(1)));
    assert_eq!(read(&wrong, &ts).err(), Some(GgufError::Malformed), "a flag as a number");
}

#[test]
fn yarn_keys_are_held_to_their_types() {
    let (meta, ts) = pieces("deepseek2", 5);
    assert!(read(&meta, &ts).unwrap().yarn.is_some());
    let with = |key: &str, value: Option<Meta>| -> Vec<(&'static str, Meta)> {
        let mut m: Vec<_> = meta.iter().filter(|(k, _)| !k.ends_with(key)).cloned().collect();
        if let Some(v) = value {
            m.push((Box::leak(format!("deepseek2{key}").into_boxed_str()), v));
        }
        m
    };
    let none = read(&with(".rope.scaling.type", None), &ts).unwrap();
    assert!(none.yarn.is_none(), "no scaling type: no YaRN");
    for (key, value) in [
        (".rope.scaling.factor", None),
        (".rope.scaling.factor", Some(Meta::F32(0.0))),
        (".rope.scaling.original_context_length", None),
        (".rope.scaling.type", Some(Meta::U32(1))),
        (".rope.scaling.yarn_log_multiplier", Some(Meta::Str("x"))),
    ] {
        assert_eq!(read(&with(key, value), &ts).err(), Some(GgufError::Malformed), "{key}");
    }
}
