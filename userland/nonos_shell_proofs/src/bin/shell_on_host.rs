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

//! The shared shell on a host terminal: the NØNOS line editor and the
//! headless session, exactly as nsh.front runs them, with the terminal this
//! program is started in standing for the nsh client's. It is how the
//! editor is seen and recorded on a development machine, before a capture
//! from a booted NØNOS. The session's host here is the proofs' scripted
//! host, which answers the clocks and randomness and refuses the rest; the
//! prompt says so (`host-side`).
//!
//! Run it in a terminal: `cargo run --bin shell_on_host`. `exit` or Ctrl-D
//! on an empty line ends it.

use nonos_shell::edit::{Attest, Caps, Colour, Editor, Event, Prompt, SessionCatalog};
use nonos_shell::out::Crlf;
use nonos_shell::session::{Flow, Session};
use nonos_shell_proofs::kit::Script;
use std::io::{Read, Write};
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn stty(args: &[&str]) -> Option<String> {
    let out =
        Command::new("stty").args(args).stdin(std::process::Stdio::inherit()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn size() -> (u16, u16) {
    stty(&["size"])
        .and_then(|s| {
            let mut it = s.split_whitespace().map(|n| n.parse::<u16>().ok());
            let rows = it.next()??;
            let cols = it.next()??;
            Some((cols, rows))
        })
        .unwrap_or((80, 24))
}

fn host() -> Script {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).ok();
    Script { random: Some(0x5a), wall_ms: now, uptime_ms: Some(1_000), ..Script::default() }
}

fn main() {
    let saved = stty(&["-g"]);
    if stty(&["raw", "-echo"]).is_none() {
        eprintln!("shell_on_host: standard input is not a terminal");
        std::process::exit(2);
    }
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin();
        let mut buf = [0u8; 4096];
        while let Ok(n) = stdin.read(&mut buf) {
            if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });

    let (cols, rows) = size();
    let mut ed = Editor::new(Caps { utf8: true, colour: Colour::Rgb, cols, rows });
    let mut session = Session::default();
    let mut prompt = Prompt {
        user: b"nonos".to_vec(),
        host: b"host-side".to_vec(),
        cwd: b"~".to_vec(),
        attest: Attest::Unknown,
        ..Prompt::default()
    };
    let start = Instant::now();
    let now = || start.elapsed().as_millis() as u64;
    let mut stdout = std::io::stdout();
    let mut out = Vec::new();
    ed.probe_encoding(now(), &mut out);
    let mut shown = (cols, rows);
    let code = 'run: loop {
        let mut events = Vec::new();
        {
            let cat = SessionCatalog(&session);
            match rx.recv_timeout(Duration::from_millis(20)) {
                Ok(bytes) => events.extend(ed.feed(&bytes, now(), &cat, &mut out)),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break 'run 0,
            }
            events.extend(ed.tick(now(), &cat, &mut out));
            let size = size();
            if size != shown {
                shown = size;
                ed.resize(size.0, size.1, &cat, &mut out);
            }
        }
        // A line typed ahead comes out of `read_line`; it is run in turn.
        let mut todo: std::collections::VecDeque<Event> = events.into();
        while let Some(e) = todo.pop_front() {
            match e {
                Event::Probed { .. } => {
                    ed.set_prompt(prompt.clone());
                    let cat = SessionCatalog(&session);
                    todo.extend(ed.read_line(&cat, &mut out));
                }
                Event::Line(line) => {
                    let mut said = Crlf::default();
                    let flow = session.run_line(&line, &mut said, &mut host());
                    out.extend_from_slice(&said.0);
                    if let Flow::Exit(code) = flow {
                        break 'run code;
                    }
                    prompt.status = session.last_status;
                    ed.set_prompt(prompt.clone());
                    let cat = SessionCatalog(&session);
                    todo.extend(ed.read_line(&cat, &mut out));
                }
                Event::Eof => {
                    out.extend_from_slice(b"exit\r\n");
                    break 'run 0;
                }
                Event::Interrupt | Event::Suspend | Event::EndOfInput => {}
            }
        }
        if !out.is_empty() {
            let _ = stdout.write_all(&out);
            let _ = stdout.flush();
            out.clear();
        }
    };
    let _ = stdout.write_all(&out);
    let _ = stdout.flush();
    if let Some(s) = saved {
        stty(&[&s]);
    }
    std::process::exit(code);
}
