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

/*
 * What `help` shows and how its rows are laid out, with nothing else in the
 * file, so the proofs render the same rows the terminal prints.
 */

use alloc::vec::Vec;

/// The width `help` has to fit: what every terminal opens at.
pub const WIDTH: usize = 80;
/// Where the text column starts, after the label, in each table; the
/// commands' own in help_lines.rs.
pub const DEEPER_PAD: usize = 13;
pub const PAGE_PAD: usize = 10;

/// What `help` says first, a line at a time, each as narrow as a row.
pub const INTRO: &[&[u8]] = &[b"Type a command and press Enter.", b"Tab completes a name."];

/// What it says last, where the screen stops: the list runs past the top
/// of a small one, and this is how to read it.
pub const OUTRO: &[u8] = b"Shift+PageUp reads back to the top.";

pub const GROUPS: &[(&[u8], &[u8])] = &[
    (b"files", b"ls  tree  cat  cd  pwd  mkdir  touch  rm  rmdir  mv  cp"),
    (b"disk", b"stat  find  du"),
    (b"text", b"head  tail  grep  wc  echo  printf  sort  uniq  cut  nl  tac  rev"),
    (b"system", b"capsules  service  ps  kill  sys  battery  about"),
    (b"session", b"id  whoami  date  uptime  latency"),
    (b"net", b"ping  ifconfig  nslookup  curl  nym"),
    (b"crypto", b"hash  rand  hex  b64  attest  pcr"),
    (b"apps", b"open  market  install  pkg  git  nox  qwen"),
];

pub const DEEPER: &[(&[u8], &[u8])] = &[
    (b"help keys", b"the keys and what they do"),
    (b"help shell", b"pipes, redirects and jobs"),
    (b"help <cmd>", b"more on one command"),
];

/// A row as plain text: indent, the label padded to `pad`, then the text.
pub fn plain_row(name: &[u8], text: &[u8], pad: usize) -> Vec<u8> {
    let mut plain = alloc::vec![b' '; 2];
    plain.extend_from_slice(name);
    plain.resize(2 + pad.max(name.len() + 1), b' ');
    plain.extend_from_slice(text);
    plain
}
