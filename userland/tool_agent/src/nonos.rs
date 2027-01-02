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

//! The ports of the agent loop filled with the calls of the kernel. Each
//! right the capsule holds is named with the call that needs it:
//!
//! - CoreExec, Memory: the program itself.
//! - IPC: MkIpcCall to engine.tide (port 4620) for the model; MkToolRun of
//!   tool.linux.box, MkProcInput, MkProcOutput, MkWait and MkKill on the box.
//! - FileSystem: the files of the run in /home/agent/<run>/ and the log of
//!   each task in /home/.city/, through vfs_pool.
//! - ProcessSpawn, granted in a development image only: MkToolRun of
//!   tool.linux.box, which the kernel starts only for a holder of it.
//!
//! No Network, no Crypto, no DriveModels: the agent reads no model file and
//! draws no random number; the word of each verdict and the id of each log are
//! digests of the run.

use std::io::BufRead;
use std::path::PathBuf;
use std::time::Instant;

use agent_run::tide::{Clock, OnEngine, Tide, Wire};
use agent_run::watch::Child;
use agent_run::{Folder, Lang, Sealed, TestBox};
use nonos_agent::boxed::{Boxed, SealedBox, Starter};
use nonos_agent::drive::{self, Boxes, Logs, Person, Ports};
use nonos_agent::print::Printer;
use nonos_agent::{models, words};
use nonos_eventlog::LogHeader;
use nonos_libc::slice::bytes::{proc_input, proc_output_into};
use nonos_libc::{ipc_call, mk_getpid, mk_kill, mk_tool_run, mk_wait};

/// The port engine.tide serves (abi/engine.toml).
const ENGINE_PORT: u64 = 4620;
/// The most one answer of the model may take: a small model on a machine
/// with no acceleration writes a file in minutes.
const ANSWER_MS: u64 = 30 * 60 * 1000;
const ETIMEDOUT: i64 = -110;
const SIGKILL: u64 = 9;
/// The box and what it runs: `linux --box strict python3 -`.
const BOX_TOOL: &[u8] = b"tool.linux.box";
const BOX_WORDS: &[u8] = b"--box\0strict\0python3\0-";
/// The same strict box, in the image of a toolchain, running the shell the
/// box has in every image (BusyBox `sh`) on the script handed to its input.
const BOX_WORDS_RUST: &[u8] = b"--box\0strict\0--in\0rust\0sh\0-s";
const BOX_WORDS_C: &[u8] = b"--box\0strict\0--in\0gcc\0sh\0-s";
const CITY_DIR: &str = "/home/.city";
const AGENT_DIR: &str = "/home/agent";

type Coder = Tide<Ipc, OnEngine, Mono>;

/// A client of engine.tide for each coder tier tried, each with the digest
/// of its own model.
struct Tides(Vec<(&'static str, Coder)>);
impl Tides {
    fn take(&mut self, tier: &str) -> Option<Coder> {
        let at = self.0.iter().position(|t| t.0 == tier)?;
        Some(self.0.swap_remove(at).1)
    }
}
impl models::Opener for Tides {
    fn open(&mut self, tier: &'static str) -> Result<bool, &'static str> {
        let digest = models::digest(tier).ok_or("the tier is not in the signed model set")?;
        let mut tide = Tide::new(Ipc, OnEngine, Mono(Instant::now()), digest, ANSWER_MS);
        let info = tide.open()?;
        self.0.push((tier, tide));
        Ok(info.streamed)
    }
    fn close(&mut self, tier: &'static str) {
        if let Some(mut t) = self.take(tier) {
            t.close_model();
        }
    }
}

struct Ipc;
impl Wire for Ipc {
    fn call(
        &mut self,
        request: &[u8],
        reply: &mut [u8],
        timeout_ms: u32,
    ) -> Result<usize, &'static str> {
        match ipc_call(ENGINE_PORT, request, reply, u64::from(timeout_ms)) {
            n if n >= 0 => Ok(n as usize),
            ETIMEDOUT => Err("engine.tide did not answer in time"),
            _ => Err(models::NOT_RUNNING),
        }
    }
}

struct Mono(Instant);
impl Clock for Mono {
    fn now_ms(&mut self) -> u64 {
        self.0.elapsed().as_millis() as u64
    }
}

/// A box started for this program.
struct Proc(u32);
impl Child for Proc {
    fn wait(&mut self, ms: u32) -> Result<Option<i32>, &'static str> {
        match mk_wait(u64::from(self.0), u64::from(ms)) {
            ETIMEDOUT => Ok(None),
            s if s < -4096 || s > i64::from(i32::MAX) => Err("the wait on the box failed"),
            s => Ok(Some(s as i32)),
        }
    }
    fn drain(&mut self, buf: &mut [u8]) -> usize {
        proc_output_into(self.0, buf).max(0) as usize
    }
    fn kill(&mut self) {
        let _ = mk_kill(u64::from(self.0), SIGKILL);
    }
}
impl Boxed for Proc {
    fn feed(&mut self, bytes: &[u8]) -> i64 {
        proc_input(u64::from(self.0), bytes)
    }
}

struct LinuxBox;
impl Starter for LinuxBox {
    fn start(&mut self) -> Result<Box<dyn Boxed>, i64> {
        self.start_in(Lang::Python)
    }
    fn start_in(&mut self, lang: Lang) -> Result<Box<dyn Boxed>, i64> {
        let words = match lang {
            Lang::Python => BOX_WORDS,
            Lang::Rust => BOX_WORDS_RUST,
            Lang::C => BOX_WORDS_C,
            Lang::Go => return Err(nonos_agent::boxed::ENOENT),
        };
        match mk_tool_run(BOX_TOOL, words) {
            pid if pid > 0 && pid <= i64::from(u32::MAX) => Ok(Box::new(Proc(pid as u32))),
            e => Err(e.min(-1)),
        }
    }
}

struct Run {
    starter: LinuxBox,
    clock: Mono,
    word: String,
    tries: u32,
    lang: Lang,
}
impl Boxes for Run {
    fn test_box(&mut self, task: usize, sealed: &Sealed) -> Box<dyn TestBox + '_> {
        self.tries += 1;
        let word = format!("{}t{task}n{}", self.word, self.tries);
        let lang = self.lang;
        Box::new(
            SealedBox::new(&mut self.starter, &mut self.clock, sealed.clone(), &word).in_lang(lang),
        )
    }
}

struct Dir(PathBuf);
impl Folder for Dir {
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), &'static str> {
        let p = self.0.join(path);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|_| "the folder of the run could not be made")?;
        }
        std::fs::write(p, bytes).map_err(|_| "the file could not be written")
    }
}

/// The logs of the tasks, each kept whole in /home/.city after each step,
/// where the City lists its recordings.
struct City {
    seed: [u8; 32],
    start_ms: u64,
    ids: Vec<[u8; 16]>,
    said: bool,
}
impl City {
    fn path(id: &[u8; 16]) -> String {
        let hex: String = id.iter().map(|b| format!("{b:02x}")).collect();
        format!("{CITY_DIR}/{hex}.nevl")
    }
}
impl Logs for City {
    fn header(&mut self, task: usize) -> LogHeader {
        let mut m = self.seed.to_vec();
        m.extend_from_slice(&(task as u64).to_le_bytes());
        let mut id = [0u8; 16];
        id.copy_from_slice(&nonos_hash::sha256(&m)[..16]);
        self.ids.push(id);
        LogHeader { log_id: id, start_ms: self.start_ms }
    }
    fn keep(&mut self, task: usize, log: &[u8]) {
        let Some(id) = self.ids.get(task.wrapping_sub(1)) else { return };
        let kept =
            std::fs::create_dir_all(CITY_DIR).and_then(|_| std::fs::write(City::path(id), log));
        if kept.is_err() && !self.said {
            self.said = true;
            println!(
                "run: the log could not be kept in {CITY_DIR}; the City will not draw this run"
            );
        }
    }
}

struct Typed;
impl Person for Typed {
    fn answer(&mut self) -> Option<String> {
        let mut line = String::new();
        match std::io::stdin().lock().read_line(&mut line) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(line),
        }
    }
}

fn wall_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn run(args: &[String]) -> i32 {
    let (goal, model, lang) = match words::read(args) {
        words::Words::Usage => {
            print!("{}", words::USAGE);
            return 0;
        }
        words::Words::Refused(why) => {
            println!("agent: {why}");
            println!("agent alone says how.");
            return 2;
        }
        words::Words::Goal { goal, model, lang } => (goal, model, lang),
    };
    if let Some(why) = drive::refused(lang) {
        println!("run: not started: {why}");
        return drive::NO_FIT;
    }
    let start_ms = wall_ms();
    let mut seed = goal.as_bytes().to_vec();
    seed.extend_from_slice(&start_ms.to_le_bytes());
    seed.extend_from_slice(&mk_getpid().to_le_bytes());
    let seed = nonos_hash::sha256(&seed);
    let name: String = seed[..4].iter().map(|b| format!("{b:02x}")).collect();
    // The word of the verdicts is from other bytes than the name of the
    // folder, which the box can read.
    let word: String = seed[16..24].iter().map(|b| format!("{b:02x}")).collect();
    let mut out = Printer::new(std::io::stdout());
    let mut tides = Tides(Vec::new());
    let chosen = models::choose(&models::order(model), &mut tides, &mut |l| out.line("engine", &l));
    let tier = match chosen {
        Ok((tier, _)) => tier,
        Err(sentence) => {
            out.line("run", &format!("not started: {sentence}"));
            return 4;
        }
    };
    let Some(mut coder) = tides.take(tier) else {
        out.line("run", "not started: engine.tide opened no coder model");
        return 4;
    };
    if let Ok(s) = coder.status() {
        let mib = |b: u64| b / (1024 * 1024);
        out.line(
            "engine",
            &format!(
                "{tier} is the coder; engine.tide holds {} models, {} sessions, {} MiB of models, {} MiB of caches",
                s.models_open,
                s.sessions_alive,
                mib(s.resident_bytes),
                mib(s.kv_bytes)
            ),
        );
    }
    let dir = PathBuf::from(format!("{AGENT_DIR}/{name}"));
    if std::fs::create_dir_all(&dir).is_err() {
        out.line("run", &format!("not started: {} could not be made", dir.display()));
        return 5;
    }
    out.line("run", &format!("the files of this run go in {}", dir.display()));
    let mut folder = Dir(dir.clone());
    let mut boxes = Run { starter: LinuxBox, clock: Mono(Instant::now()), word, tries: 0, lang };
    let mut city = City { seed, start_ms, ids: Vec::new(), said: false };
    let mut clock = Mono(Instant::now());
    let ports =
        Ports { folder: &mut folder, boxes: &mut boxes, logs: &mut city, clock: &mut clock };
    let done = drive::goal_in(lang, &goal, &mut coder, &mut Typed, ports, &mut out);
    coder.close_model();
    for id in &city.ids {
        out.line("run", &format!("the City reads this run from {}", City::path(id)));
    }
    done.code
}
