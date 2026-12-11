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

//! A program stdout and stderr read as it runs, so a full pipe never
//! stalls it, and kept to their last bytes: a model reads the end of a
//! failure, where the reason usually is.

use std::io::Read;
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// The most bytes of output kept.
const KEEP: usize = 12 * 1024;

pub struct Capture {
    out: Arc<Mutex<Vec<u8>>>,
    readers: Vec<JoinHandle<()>>,
}

impl Capture {
    pub fn start(child: &mut Child) -> Capture {
        let out = Arc::new(Mutex::new(Vec::new()));
        let mut readers = Vec::new();
        let streams: [Option<Box<dyn Read + Send>>; 2] = [
            child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>),
            child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>),
        ];
        for mut stream in streams.into_iter().flatten() {
            let out = Arc::clone(&out);
            readers.push(std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                while let Ok(n @ 1..) = stream.read(&mut buf) {
                    if let Ok(mut o) = out.lock() {
                        o.extend_from_slice(&buf[..n]);
                        let over = o.len().saturating_sub(KEEP);
                        o.drain(..over);
                    }
                }
            }));
        }
        Capture { out, readers }
    }

    pub fn finish(self) -> String {
        // A reader ends when its pipe closes, which the end of the program makes so.
        let lost = self.readers.into_iter().map(|r| r.join()).filter(Result::is_err).count();
        let (mut text, poisoned) = match self.out.lock() {
            Ok(o) => (String::from_utf8_lossy(&o).into_owned(), false),
            Err(p) => (String::from_utf8_lossy(&p.into_inner()).into_owned(), true),
        };
        // Whoever reads the output, a model or a person, is told it is cut.
        if lost > 0 || poisoned {
            text.push_str("\n(the forge could not read all of this program's output)\n");
        }
        text
    }
}
