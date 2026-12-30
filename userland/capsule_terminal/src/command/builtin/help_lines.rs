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

//! One plain line for each command `help` lists, short enough that a row
//! reads whole on a small screen at the largest text size, with nothing
//! else in the file, so the proofs read the same lines the terminal prints.
//! `help <cmd>` says the rest.

/// The widest a row of `help` may be: the columns a 1024 by 768 screen
/// holds at the largest text size Settings offers, the Terminal zoomed all
/// the way in.
pub const NARROW: usize = 42;
/// Where the line starts, after the command, in each row.
pub const LINE_PAD: usize = 10;

pub const LINES: &[(&[u8], &[u8])] = &[
    (b"ls", b"list what a folder holds"),
    (b"tree", b"show a folder and all in it"),
    (b"cat", b"print what a file holds"),
    (b"cd", b"go to another folder"),
    (b"pwd", b"say which folder you are in"),
    (b"mkdir", b"make a folder"),
    (b"touch", b"make an empty file"),
    (b"rm", b"delete files or folders"),
    (b"rmdir", b"delete an empty folder"),
    (b"mv", b"move or rename"),
    (b"cp", b"copy files or folders"),
    (b"stat", b"the size and time of a file"),
    (b"find", b"look for files by name"),
    (b"du", b"how much room files take"),
    (b"head", b"the first lines of a file"),
    (b"tail", b"the last lines of a file"),
    (b"grep", b"the lines that hold a word"),
    (b"wc", b"count lines, words and bytes"),
    (b"echo", b"print the words given to it"),
    (b"printf", b"print through a format"),
    (b"sort", b"put lines in order"),
    (b"uniq", b"drop repeated lines"),
    (b"cut", b"pick columns from each line"),
    (b"nl", b"number the lines"),
    (b"tac", b"the lines, last first"),
    (b"rev", b"each line backwards"),
    (b"capsules", b"what runs and what it may do"),
    (b"service", b"which program answers a name"),
    (b"ps", b"every process and its memory"),
    (b"kill", b"stop a process"),
    (b"sys", b"the system's version and build"),
    (b"battery", b"how charged the battery is"),
    (b"about", b"what this Terminal is"),
    (b"id", b"the same as whoami"),
    (b"whoami", b"your user name"),
    (b"date", b"the date and time, in UTC"),
    (b"uptime", b"how long the system has run"),
    (b"latency", b"how fast keys reach the screen"),
    (b"ping", b"check that a host answers"),
    (b"ifconfig", b"network links and addresses"),
    (b"nslookup", b"the address of a name"),
    (b"curl", b"fetch a web address"),
    (b"nym", b"the mixnet's state"),
    (b"hash", b"the hash of the words given"),
    (b"rand", b"random bytes, as hex"),
    (b"hex", b"bytes as hex, and back"),
    (b"b64", b"base64, and back"),
    (b"attest", b"what was checked at boot"),
    (b"pcr", b"the measured-boot hashes"),
    (b"open", b"open files, editor or settings"),
    (b"market", b"the apps you can install"),
    (b"install", b"check and start an app"),
    (b"pkg", b"add, remove or list packages"),
    (b"git", b"work with git repositories"),
    (b"nox", b"the nox commands"),
    (b"qwen", b"ask a model on this machine"),
];

// A line too long to read whole there fails the build, not the screen.
const _: () = {
    let mut i = 0;
    while i < LINES.len() {
        assert!(2 + LINE_PAD + LINES[i].1.len() <= NARROW, "a help line is too long");
        assert!(LINES[i].0.len() < LINE_PAD, "a command is too long for its column");
        i += 1;
    }
};

/// The line for `name`, if `help` lists it.
pub fn line_of(name: &[u8]) -> Option<&'static [u8]> {
    LINES.iter().find(|(n, _)| *n == name).map(|(_, l)| *l)
}
