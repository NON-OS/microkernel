/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

//! A network's name as a person is shown it. Any access point names
//! itself, in up to 32 bytes it chooses: not always UTF-8, and free to hold
//! a newline, an escape, a direction override that turns the rest of the
//! line about, or a mark of no width that makes two names look the same.
//! Each byte that is not UTF-8, and each control, format or direction
//! character, is shown as `?`, so a name can neither hide part of itself
//! nor move what is drawn after it; any other space is a plain space; a
//! letter of any script is kept. Never longer than the name it came from.

use crate::network::SSID_MAX;

/// What stands for a byte or character the name cannot show as itself.
const STAND_IN: char = '?';

/// A network's name, made fit to show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ShownName {
    bytes: [u8; SSID_MAX],
    len: usize,
}

/// Whether `c` moves, hides or turns text rather than showing as itself.
fn unshown(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}')
        || c == '\u{FEFF}'
}

impl ShownName {
    /// `ssid` made fit to show; past `SSID_MAX` bytes it is not read.
    pub fn of(ssid: &[u8]) -> Self {
        let mut out = Self { bytes: [0; SSID_MAX], len: 0 };
        let mut rest = &ssid[..ssid.len().min(SSID_MAX)];
        while !rest.is_empty() {
            let (good, bad) = match core::str::from_utf8(rest) {
                Ok(s) => (s, 0),
                Err(e) => {
                    let good = core::str::from_utf8(&rest[..e.valid_up_to()]).unwrap_or("");
                    (good, e.error_len().unwrap_or(rest.len() - e.valid_up_to()))
                }
            };
            for c in good.chars() {
                out.put(match c {
                    c if unshown(c) => STAND_IN,
                    c if c.is_whitespace() => ' ',
                    c => c,
                });
            }
            if bad > 0 {
                out.put(STAND_IN);
            }
            rest = &rest[good.len() + bad..];
        }
        out
    }

    /// Room is never short: each character put is no longer than what it
    /// stands for.
    fn put(&mut self, c: char) {
        let n = c.len_utf8();
        if self.len + n <= SSID_MAX {
            c.encode_utf8(&mut self.bytes[self.len..]);
            self.len += n;
        }
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }

    /// Nothing to show but spaces, or nothing at all: a hidden network.
    pub fn is_blank(&self) -> bool {
        self.as_str().trim().is_empty()
    }
}

/// Read as the text it is.
impl core::ops::Deref for ShownName {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl core::fmt::Display for ShownName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl PartialEq<&str> for ShownName {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}
