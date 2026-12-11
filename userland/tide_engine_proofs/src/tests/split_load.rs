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
//! A split model read from its files by tide_bench lies in memory exactly
//! as the parts laid end to end with zero gaps, read straight into one
//! buffer of the whole size, and its shape is the whole model.

use super::split::{laid, parts};
use crate::tiny::model;
use tide_bench::Loaded;
use tide_engine::gguf::Gguf;
use tide_engine::model::Config;

#[test]
fn the_parts_on_disk_load_as_laid() {
    let dir = std::env::temp_dir().join(format!("tide-split-load-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let parts = parts("qwen3");
    for (k, p) in parts.iter().enumerate() {
        std::fs::write(dir.join(format!("tiny-{:05}-of-00003.gguf", k + 1)), p).unwrap();
    }
    let loaded = Loaded::open(&dir.join("tiny-00001-of-00003.gguf"));
    std::fs::remove_dir_all(&dir).unwrap();
    let loaded = loaded.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(loaded.file, laid(&parts), "the bytes as laid");
    assert_eq!(loaded.file.capacity(), loaded.file.len(), "one buffer of the whole size");
    let whole = Config::read(&Gguf::parse(&model("qwen3", 11)).unwrap()).unwrap();
    assert_eq!(loaded.cfg, whole);
}
