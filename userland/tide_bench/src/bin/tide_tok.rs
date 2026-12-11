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
//! tide-tok MODEL FILE: the tokens of the text of FILE under the tokenizer of MODEL,
//! one id a line, as the tokenizer of llama.cpp gives them with special tokens
//! parsed, to set beside its ids.

use std::io::Write;
use std::path::Path;
use tide_text::Tokenizer;

fn fail(why: String) -> ! {
    eprintln!("tide-tok: {why}");
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: tide-tok MODEL FILE");
        std::process::exit(2);
    }
    let g = tide_bench::header(Path::new(&args[1])).unwrap_or_else(|e| fail(e));
    let t = Tokenizer::read(&g).unwrap_or_else(|e| fail(format!("tokenizer: {e:?}")));
    let text = std::fs::read(&args[2]).unwrap_or_else(|e| fail(format!("{}: {e}", args[2])));
    let text = String::from_utf8(text).unwrap_or_else(|_| fail("not UTF-8".into()));
    let ids = t.encode(&text);
    let mut out = std::io::stdout().lock();
    for id in &ids {
        let _ = writeln!(out, "{id}");
    }
}
