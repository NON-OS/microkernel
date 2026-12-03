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

//! The demo client at a terminal: the same real `nsh_client`, fixture user
//! and attestation check as `run_client`, with the person's terminal behind
//! it as the `nsh` binary puts it, in raw mode, every key sent as typed,
//! the window size sent at login and again when it changes, the shell's
//! output drawn as it comes. Ctrl-] closes the session, as in `nsh`.

use super::tty_keys::{forward, keys};
use super::tty_size::{start, Sized};
use super::{urandom, Clock};
use nsh_client::connect::term::Raw;
use nsh_client::Event as C;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// Run one session at this terminal; the shell's exit status, if it sent one.
pub fn run_tty(mut sock: TcpStream) -> Option<i32> {
    sock.set_read_timeout(Some(Duration::from_millis(20))).ok();
    let mut c = start(&Clock::start())?;
    let (raw, keys, mut sized) = (Raw::enter(), keys(), Sized::default());
    let mut stdout = std::io::stdout();
    let (mut buf, mut status, mut typing) = (vec![0u8; 65_536], None, false);
    while !c.is_over() {
        if sock.write_all(&c.take_output()).is_err() {
            break;
        }
        match sock.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if c.feed(&buf[..n], &mut urandom).is_err() {
                    break;
                }
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => break,
        }
        for e in c.events() {
            match e {
                C::LoggedIn(_) => typing = true,
                C::Output(b) => {
                    let _ = stdout.write_all(&b);
                    let _ = stdout.flush();
                }
                C::Exit(s) => status = Some(s),
                _ => {}
            }
        }
        if typing {
            sized.follow(&mut c, &raw);
            typing = forward(&mut c, &keys);
        }
    }
    let _ = sock.write_all(&c.take_output());
    drop(raw);
    status
}
