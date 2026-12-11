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
//! `forge pack <out> --adapter <gguf> --base <gguf> --examples <jsonl>
//! --suite <benchmark> --scored <runs> --baseline <runs>`: a LoRA adapter
//! made a skill pack, with the held-out score it is offered on.

use std::path::Path;

use super::args::Args;
use super::run::config;
use crate::bench::{pack as write, Pack};

pub fn pack(a: &Args, out: &Path) -> Result<String, String> {
    let cfg = config(a)?;
    let p = |f: &str| a.need(f).map(Path::new);
    write(&Pack {
        out,
        adapter: p("adapter")?,
        base: p("base")?,
        examples: p("examples")?,
        suite: p("suite")?,
        scored: p("scored")?,
        baseline: p("baseline")?,
        tools: &cfg.tools,
    })
}
