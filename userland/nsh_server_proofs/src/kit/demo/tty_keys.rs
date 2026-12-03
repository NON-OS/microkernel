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

//! The keys typed at the terminal behind `run_tty`, read on a thread of
//! their own and sent to the session as typed.

use super::client::Loop;
use nsh_client::connect::term::CLOSE_KEY;
use std::io::Read;
use std::sync::mpsc::{self, Receiver};

/// The bytes typed at this terminal, as they are read.
pub fn keys() -> Receiver<Vec<u8>> {
    let (tx, keys) = mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin();
        let mut buf = [0u8; 4096];
        while let Ok(n) = stdin.read(&mut buf) {
            if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });
    keys
}

/// Send every key typed so far, as typed. Ctrl-] closes the session, and
/// what was typed before it is sent first. False once the session is closed.
pub fn forward(c: &mut Loop, keys: &Receiver<Vec<u8>>) -> bool {
    while let Ok(bytes) = keys.try_recv() {
        match bytes.iter().position(|b| *b == CLOSE_KEY) {
            Some(at) => {
                if at > 0 {
                    let _ = c.input(&bytes[..at]);
                }
                let _ = c.close();
                return false;
            }
            None => {
                let _ = c.input(&bytes);
            }
        }
    }
    true
}
