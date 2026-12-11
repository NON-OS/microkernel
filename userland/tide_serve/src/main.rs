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
//! tide-serve -m MODEL [--host H] [--port P] [-t THREADS] [-c CONTEXT]
//! [-np N] [--streamed | --resident] [--records DIR]: the Tide engine on
//! MODEL (its first part, if split) behind llama.cpp server endpoints,
//! GET /health and POST /v1/chat/completions, N requests riding the waves
//! together. A thread reads the request of each connection and hands the engine
//! the chat requests; the engine answers each when its tokens are done.

use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::mpsc::{channel, Sender};
use tide_bench::{best, header, parts, records, Loaded, Streamed as Open, Threads};
use tide_engine::engine::{Engine, ModelId, Resident, Runner, Streamed};
use tide_engine::forward::Ctx;
use tide_engine::model::Resident as Whole;
use tide_engine::tide::{Hooks, Tide};
use tide_serve::args::{parse, Args};
use tide_serve::ask::Model;
use tide_serve::serve::{self, Job};
use tide_serve::{chat, http};
use tide_text::{Template, Tokenizer};

fn fail(why: String) -> ! {
    eprintln!("tide-serve: {why}");
    std::process::exit(1)
}

/// Whether the files of the model take the memory of more than half the machine.
/// When the memory cannot be read the model rides the tide, which fits
/// any memory, and the log says why.
fn too_large(model: &Path) -> bool {
    let bytes: u64 =
        parts::paths(model).iter().filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len()).sum();
    let total_kib: Option<u64> = std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|m| m.lines().find(|l| l.starts_with("MemTotal:")).map(String::from))
        .and_then(|l| l.split_whitespace().nth(1).and_then(|n| n.parse::<u64>().ok()));
    match total_kib {
        Some(kib) => bytes > kib * 1024 / 2,
        None => {
            eprintln!("tide-serve: /proc/meminfo gave no MemTotal; the model rides the tide");
            true
        }
    }
}

/// The reading thread: the request of each connection read and parsed; health
/// and refusals answered here, chat requests handed to the engine.
fn read_requests(listener: TcpListener, jobs: Sender<Job<TcpStream>>) {
    for stream in listener.incoming() {
        let stream = match stream {
            Ok(s) => s,
            Err(e) => {
                eprintln!("tide-serve: a connection failed before its request: {e}");
                continue;
            }
        };
        let (status, body) = match http::read(&stream) {
            Err(why) => (400, chat::error(&why)),
            Ok(r) => match (r.method.as_str(), r.path.as_str()) {
                ("GET", "/health") => (200, br#"{"status":"ok"}"#.to_vec()),
                ("POST", "/v1/chat/completions") => match chat::parse(&r.body) {
                    Err(why) => (400, chat::error(&why)),
                    Ok(ask) => match jobs.send(Job { ask, out: stream }) {
                        Ok(()) => continue,
                        Err(_) => return,
                    },
                },
                _ => (404, chat::error("no such endpoint")),
            },
        };
        if let Err(e) = http::write(&stream, status, &body) {
            eprintln!("tide-serve: an answer could not be sent: {e}");
        }
    }
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let a: Args = parse(&words).unwrap_or_else(|e| fail(e));
    let g = header(&a.model).unwrap_or_else(|e| fail(e));
    let tokenizer = Tokenizer::read(&g).unwrap_or_else(|e| fail(format!("tokenizer: {e:?}")));
    let jinja =
        g.str(b"tokenizer.chat_template").unwrap_or_else(|_| fail("no chat template".into()));
    let template = Template::detect(&String::from_utf8_lossy(jinja))
        .unwrap_or_else(|e| fail(format!("template: {e:?}")));
    let pool = Threads::new(a.threads).unwrap_or_else(|e| fail(e));
    let k = best();
    // The receipts and records name the model by its (first part) SHA-256.
    let sha256 = records::file_sha256(&a.model).unwrap_or_else(|e| fail(e));
    if tide_engine::catalogue::files(&sha256).is_none() {
        eprintln!("tide-serve: this model is not in the signed set (MODELS.md)");
    }
    if let Some(dir) = &a.records {
        std::fs::create_dir_all(dir).unwrap_or_else(|e| fail(format!("{}: {e}", dir.display())));
    }
    let id = ModelId { sha256, cpu_class: k.class, engine_version: 1 };
    let name = a.model.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
    let listener = TcpListener::bind((a.host.as_str(), a.port))
        .unwrap_or_else(|e| fail(format!("{}:{}: {e}", a.host, a.port)));
    let (jobs, inbox) = channel();
    std::thread::spawn(move || read_requests(listener, jobs));
    let (records, parallel) = (a.records.clone(), a.parallel);
    let model = |engine: Engine, runner: &mut dyn Runner| {
        let mut m = Model { engine, runner, tokenizer, template, context: a.context, records };
        serve::run(&mut m, &inbox, parallel, &name)
    };
    if a.streamed.unwrap_or_else(|| too_large(&a.model)) {
        let (cfg, refs, plan, mut io) = Open::open(&a.model).unwrap_or_else(|e| fail(e));
        let tide = Tide {
            pool: &pool,
            kernels: k,
            cfg: &cfg,
            refs: &refs,
            plan: &plan,
            hooks: Hooks::default(),
        };
        model(Engine::new(cfg, id), &mut Streamed { tide, io: &mut io })
    } else {
        let m = Loaded::open(&a.model).unwrap_or_else(|e| fail(e));
        let store = Whole { file: &m.file };
        let cx = Ctx { pool: &pool, kernels: k, store: &store, cfg: &m.cfg, refs: &m.refs };
        model(Engine::new(m.cfg, id), &mut Resident::new(cx))
    }
}
