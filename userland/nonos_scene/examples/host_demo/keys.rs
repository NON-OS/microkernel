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

//! Host walking keys: raw tty, w a s d, q quits. No key-up on a byte stream,
//! so a key holds `HOLD` past its last autorepeat; NONOS gets real key-ups.

use super::host::stty;
use std::io::Read;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

const HOLD: Duration = Duration::from_millis(120);

pub struct Keys {
    rx: Receiver<u8>,
    last: [Option<Instant>; 4],
    pub quit: bool,
}

impl Keys {
    pub fn open() -> Keys {
        stty("raw");
        stty("-echo");
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut b = [0u8; 1];
            while std::io::stdin().read(&mut b).is_ok_and(|n| n == 1) {
                if tx.send(b[0]).is_err() {
                    break;
                }
            }
        });
        Keys { rx, last: [None; 4], quit: false }
    }

    /// The screen direction (x right, y up) held now.
    fn held(&mut self) -> (f32, f32) {
        let now = Instant::now();
        while let Ok(b) = self.rx.try_recv() {
            self.quit |= b == b'q' || b == 3;
            if let Some(i) = b"wsad".iter().position(|&k| k == b) {
                self.last[i] = Some(now);
            }
        }
        let on = |k: Option<Instant>| k.is_some_and(|t| now - t < HOLD) as i32 as f32;
        let [w, s, a, d] = self.last;
        (on(d) - on(a), on(w) - on(s))
    }

    /// Walk `r` the way the keys hold for `dt` seconds; true to quit.
    pub fn walk(&mut self, r: &mut nonos_scene::Renderer, dt: f32) -> bool {
        let (sx, sy) = self.held();
        r.walk(sx, sy, dt);
        self.quit
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        stty("sane");
    }
}
