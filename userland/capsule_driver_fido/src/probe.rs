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

//! At bind, a key is asked authenticatorGetInfo and the CTAP versions it
//! names go to the log, so a booted run shows a real key speaking CTAP2.
//! The command needs no credential and no touch, and its answer changes
//! nothing: a key that gives none is served all the same. Only printable
//! ASCII of the key's text reaches the log.

use nonos_libc::{mk_idle_ms, Deadline};
use nonos_usbnet::say::say_port;
use nonos_usbnet::xhci::XhciBus;

use crate::ctaphid::{get_info, Channel};
use crate::getinfo::{versions, Versions};
use crate::run::TAG;

/// How long the key has to answer. GetInfo waits on no touch, so a key
/// answers it at once; this bounds how long a mute key holds up bind.
const INFO_MS: u64 = 1_000;
/// The longest version string logged; CTAP's are at most 12 bytes.
const NAME_MAX: usize = 24;
/// The text after the port; the log line cuts what does not fit.
const TEXT_MAX: usize = 128;

pub fn probe(bus: &mut XhciBus, port: u8, dci: (u8, u8), ch: &Channel) {
    let deadline = Deadline::after_ms(INFO_MS);
    let wait = || {
        let _ = mk_idle_ms(1);
        !deadline.expired()
    };
    match get_info(bus, dci, ch.cid, wait) {
        Err(e) => say_port(TAG, port, None, b"no GetInfo answer", Some(e)),
        Ok(answer) => match versions(&answer) {
            Some(v) => say_versions(port, &v),
            None => say_port(TAG, port, None, b"GetInfo answer not readable", None),
        },
    }
}

fn say_versions(port: u8, v: &Versions<'_>) {
    let mut text = Text { buf: [0; TEXT_MAX], n: 0 };
    text.put(b"CTAP versions");
    for name in &v.list[..v.n] {
        text.put(b" ");
        text.put(if printable(name) { name } else { b"?" });
    }
    if v.n == 0 {
        text.put(b" none named");
    }
    say_port(TAG, port, None, &text.buf[..text.n], None);
}

/// Text built in place, cut at TEXT_MAX.
struct Text {
    buf: [u8; TEXT_MAX],
    n: usize,
}

impl Text {
    fn put(&mut self, b: &[u8]) {
        let take = b.len().min(TEXT_MAX - self.n);
        self.buf[self.n..self.n + take].copy_from_slice(&b[..take]);
        self.n += take;
    }
}

fn printable(name: &[u8]) -> bool {
    !name.is_empty() && name.len() <= NAME_MAX && name.iter().all(|b| (0x21..=0x7E).contains(b))
}
