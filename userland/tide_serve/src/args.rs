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
//! The command line the server of llama.cpp takes, as much of it as the agents
//! pass: `-m MODEL --host HOST --port PORT -t THREADS -c CONTEXT -np N`,
//! N the requests that ride the waves together (at most `MOST_PARALLEL`).
//! `--streamed` and `--resident` choose where the weights live; without
//! either, a model larger than half the memory of the machine rides the tide.
//! `--records DIR` keeps the inference record of every request there.

use std::path::PathBuf;

/// The most requests one server carries in a wave.
pub const MOST_PARALLEL: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    pub model: PathBuf,
    pub host: String,
    pub port: u16,
    pub threads: usize,
    pub context: usize,
    pub streamed: Option<bool>,
    pub parallel: usize,
    pub records: Option<PathBuf>,
}

pub fn parse(words: &[String]) -> Result<Args, String> {
    let mut a = Args {
        model: PathBuf::new(),
        host: "127.0.0.1".into(),
        port: 8080,
        threads: 4,
        context: 4096,
        streamed: None,
        parallel: 1,
        records: None,
    };
    let mut it = words.iter();
    while let Some(w) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        let number = |v: String, name: &str| {
            v.parse::<usize>().map_err(|_| format!("{name}: {v} is not a number"))
        };
        match w.as_str() {
            "-m" | "--model" => a.model = value(w)?.into(),
            "--host" => a.host = value(w)?,
            "--port" => {
                a.port = number(value(w)?, w)?.try_into().map_err(|_| "--port: too large")?
            }
            "-t" | "--threads" => a.threads = number(value(w)?, w)?.max(1),
            "-c" | "--ctx-size" => a.context = number(value(w)?, w)?,
            "-np" | "--parallel" => {
                a.parallel = number(value(w)?, w)?;
                if !(1..=MOST_PARALLEL).contains(&a.parallel) {
                    return Err(format!("-np: 1 to {MOST_PARALLEL} requests"));
                }
            }
            "--records" => a.records = Some(value(w)?.into()),
            "--streamed" => a.streamed = Some(true),
            "--resident" => a.streamed = Some(false),
            "--lora" => return Err("--lora: adapters are not taken".into()),
            other => return Err(format!("{other}: not an option")),
        }
    }
    if a.model.as_os_str().is_empty() {
        return Err("-m MODEL is needed".into());
    }
    Ok(a)
}
