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

//! What every name the session runs does, in one table: the line `help`
//! lists it with, the page `help NAME` and `man NAME` print, and the
//! description the completion menu shows beside it. One table, so the
//! three can never disagree, and the proofs check it names exactly the
//! commands, filters and control words the session runs.

/// Where a name is listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Text,
    System,
    Network,
    Session,
    Filter,
    Control,
}

pub struct Page {
    pub name: &'static [u8],
    pub group: Group,
    /// One line: what it does.
    pub summary: &'static [u8],
    /// How it is written; one form a line.
    pub usage: &'static [&'static [u8]],
    /// What it does, in lines of at most 76 columns.
    pub body: &'static [&'static [u8]],
    /// Lines to try.
    pub examples: &'static [&'static [u8]],
    /// Another name for the same command, if it has one.
    pub also: Option<&'static [u8]>,
}

const fn page(
    name: &'static [u8],
    group: Group,
    summary: &'static [u8],
    usage: &'static [&'static [u8]],
    body: &'static [&'static [u8]],
    examples: &'static [&'static [u8]],
) -> Page {
    Page { name, group, summary, usage, body, examples, also: None }
}

const fn twin(mut p: Page, also: &'static [u8]) -> Page {
    p.also = Some(also);
    p
}

use Group::*;

pub const PAGES: &[Page] = &[
    // Text
    page(
        b"echo",
        Text,
        b"print its words",
        &[b"echo [WORD...]"],
        &[
            b"Writes the words with one space between them and ends the line.",
            b"A line is held to the terminal's width.",
        ],
        &[b"echo hello world", b"echo status $?"],
    ),
    page(
        b"printf",
        Text,
        b"print through a format",
        &[b"printf FORMAT [ARG...]"],
        &[
            b"Writes the arguments through FORMAT: the escapes \\n \\t \\r \\\\ \\0 and",
            b"the conversions %s %d %i %x %o %c %%. The format is used again while",
            b"arguments remain. No newline is added that the format does not hold.",
        ],
        &[b"printf '%s has %d bytes\\n' key 32", b"printf '%x\\n' 255"],
    ),
    page(
        b"seq",
        Text,
        b"print a column of numbers",
        &[b"seq LAST", b"seq FIRST LAST", b"seq FIRST STEP LAST"],
        &[
            b"One integer a line, from FIRST (1 if not given) to LAST by STEP (1 if",
            b"not given), up or down. Stops after 100000 rows and says so.",
        ],
        &[b"seq 3", b"seq 10 -2 0", b"seq 5 | tail -n 2"],
    ),
    page(
        b"hex",
        Text,
        b"bytes as hex, or hex back to text",
        &[b"hex TEXT...", b"hex -d HEX..."],
        &[
            b"Writes the words, joined by one space, as lowercase hex. With -d,",
            b"reads hex (spaces allowed) back into text; an odd count of digits or",
            b"a byte that is not hex fails.",
        ],
        &[b"hex nonos", b"hex -d 6e 6f 6e 6f 73"],
    ),
    page(
        b"b64",
        Text,
        b"text as base64, or base64 back to text",
        &[b"b64 TEXT...", b"b64 -d BASE64"],
        &[
            b"Writes the words, joined by one space, as base64. With -d, decodes it",
            b"back; anything that is not base64 fails.",
        ],
        &[b"b64 hello", b"b64 -d aGVsbG8="],
    ),
    page(
        b"hash",
        Text,
        b"digest of its words",
        &[b"hash [-a sha256|sha512] TEXT..."],
        &[
            b"Writes the SHA-256 digest of the words joined by one space, in",
            b"lowercase hex; -a sha512 for SHA-512.",
        ],
        &[b"hash nonos", b"hash -a sha512 nonos"],
    ),
    page(
        b"rand",
        Text,
        b"random bytes from the kernel",
        &[b"rand [COUNT]"],
        &[
            b"Asks the kernel's generator for COUNT bytes (16 if not given, at",
            b"most 256) and writes them as hex. Fails if the machine refuses.",
        ],
        &[b"rand", b"rand 32"],
    ),
    page(
        b"ed25519",
        Text,
        b"Ed25519 keys, signatures and checks",
        &[
            b"ed25519 keygen",
            b"ed25519 sign SEED TEXT...",
            b"ed25519 verify PUBLIC SIGNATURE TEXT...",
        ],
        &[
            b"Signs and checks the words of TEXT joined by one space. Keys and",
            b"signatures are lowercase hex. keygen draws a seed from the kernel and",
            b"prints it with its public key: anyone who reads the session reads the",
            b"seed, so it is for test keys only. verify fails on a bad signature.",
        ],
        &[b"ed25519 keygen", b"ed25519 verify PUBLIC SIG release 1.0"],
    ),
    page(
        b"basename",
        Text,
        b"the last part of a path",
        &[b"basename PATH [SUFFIX]"],
        &[b"Writes PATH without its directories, and without SUFFIX if it ends", b"with it."],
        &[b"basename /etc/nonos.toml .toml"],
    ),
    page(
        b"dirname",
        Text,
        b"a path without its last part",
        &[b"dirname PATH"],
        &[b"Writes the directory PATH is in."],
        &[b"dirname /etc/nonos.toml"],
    ),
    page(
        b"diff",
        Text,
        b"the lines that differ between two files",
        &[b"diff FILE1 FILE2"],
        &[
            b"Writes `< ` before each line only in FILE1 and `> ` before each line",
            b"only in FILE2, in file order. Equal files print nothing and succeed;",
            b"files that differ fail. Each file is held to 64 KiB and 512 lines.",
            b"Needs files: a remote session has none, and says so.",
        ],
        &[b"diff a.txt b.txt"],
    ),
    page(
        b"test",
        Text,
        b"compare words and numbers",
        &[
            b"test A = B",
            b"test A != B",
            b"test N -eq|-ne|-lt|-le|-gt|-ge M",
            b"test -n S",
            b"test -z S",
        ],
        &[
            b"Succeeds when the comparison holds and fails when it does not, for",
            b"if, while, && and ||. Prints nothing.",
        ],
        &[b"if test $? -eq 0; then echo ok; fi"],
    ),
    // System
    page(
        b"date",
        System,
        b"the date and time, in UTC",
        &[b"date"],
        &[b"Writes the machine's clock as YYYY-MM-DD HH:MM:SS UTC."],
        &[b"date"],
    ),
    page(
        b"uptime",
        System,
        b"how long the machine has run",
        &[b"uptime"],
        &[b"Writes the time since boot as up Hh Mm Ss."],
        &[b"uptime"],
    ),
    page(
        b"mem",
        System,
        b"memory in use, of the total",
        &[b"mem"],
        &[b"Writes the memory the machine's processes hold and the total, in KiB."],
        &[b"mem"],
    ),
    page(
        b"ps",
        System,
        b"the machine's processes",
        &[b"ps"],
        &[
            b"One line a process: its pid, its parent, its state and its name. Any",
            b"byte of a name outside printable ASCII is shown as ?.",
        ],
        &[b"ps", b"ps | grep nsh"],
    ),
    page(
        b"attest",
        System,
        b"what the boot's measurement recorded",
        &[b"attest"],
        &[
            b"Writes the loader's verdicts, the proof that admitted the kernel, and",
            b"the kernel's and this program's digests, as the kernel recorded them.",
        ],
        &[b"attest"],
    ),
    page(
        b"pcr",
        System,
        b"the boot's measured digests",
        &[b"pcr"],
        &[b"Writes the digests the kernel recorded for this boot."],
        &[b"pcr"],
    ),
    twin(
        page(
            b"service",
            System,
            b"where a named service is served",
            &[b"service NAME..."],
            &[
                b"One line a name: the port and the pid the kernel's registry gives it.",
                b"Fails if a name is not registered. A name is 1 to 64 printable bytes.",
                b"Needs the IPC capability of the login's role.",
            ],
            &[b"service nsh.front net.sockets"],
        ),
        b"svc",
    ),
    twin(
        page(
            b"svc",
            System,
            b"where a named service is served",
            &[b"svc NAME..."],
            &[b"Another name for service."],
            &[b"svc net.dns"],
        ),
        b"service",
    ),
    page(
        b"version",
        System,
        b"the NONOS release",
        &[b"version"],
        &[b"Writes the release this machine runs."],
        &[b"version"],
    ),
    page(
        b"whoami",
        System,
        b"the login this session runs as",
        &[b"whoami"],
        &[b"Writes the user, the role, and the SHA-512 digest of the user's key."],
        &[b"whoami"],
    ),
    // Network
    page(
        b"nslookup",
        Network,
        b"the address of a host name",
        &[b"nslookup HOST"],
        &[
            b"Asks the machine's resolver for HOST's address, waiting at most 6 s.",
            b"Only while the network is Direct, and only with the Network",
            b"capability of the login's role; otherwise it says why and sends",
            b"nothing.",
        ],
        &[b"nslookup nonos.software"],
    ),
    page(
        b"ping",
        Network,
        b"whether a host answers",
        &[b"ping HOST"],
        &[
            b"Sends 4 echo requests, waiting at most 1 s for each answer, and",
            b"writes each round trip. Only while the network is Direct, and only",
            b"with the Network capability of the login's role.",
        ],
        &[b"ping 10.0.2.2"],
    ),
    // Session
    page(
        b"set",
        Session,
        b"set a variable",
        &[b"set NAME [VALUE...]", b"NAME=VALUE"],
        &[
            b"Sets NAME to the words of VALUE joined by one space. $NAME reads it",
            b"back. A value is held to 1024 bytes and a session to 256 variables.",
        ],
        &[b"set host nonos", b"echo $host"],
    ),
    page(
        b"unset",
        Session,
        b"remove a variable",
        &[b"unset NAME"],
        &[b"Removes NAME. Removing one that is not set succeeds."],
        &[b"unset host"],
    ),
    page(
        b"env",
        Session,
        b"the variables set",
        &[b"env"],
        &[b"One line a variable: NAME=VALUE."],
        &[b"env"],
    ),
    page(
        b"alias",
        Session,
        b"list or set an alias",
        &[b"alias", b"alias NAME WORD..."],
        &[
            b"With no arguments, lists the aliases. With them, NAME becomes the",
            b"words: a command starting with NAME runs them instead, once, never",
            b"through another alias. 64 aliases a session, 1024 bytes each.",
        ],
        &[b"alias ll ps", b"alias"],
    ),
    page(
        b"unalias",
        Session,
        b"remove an alias",
        &[b"unalias NAME"],
        &[b"Removes the alias NAME."],
        &[b"unalias ll"],
    ),
    twin(
        page(
            b"type",
            Session,
            b"what a name runs",
            &[b"type NAME..."],
            &[
                b"Says for each name whether it is an alias, a command, a filter or a",
                b"control word, in the order the session looks. Fails if a name runs",
                b"nothing.",
            ],
            &[b"type echo grep if nosuch"],
        ),
        b"which",
    ),
    twin(
        page(
            b"which",
            Session,
            b"what a name runs",
            &[b"which NAME..."],
            &[b"Another name for type."],
            &[b"which seq"],
        ),
        b"type",
    ),
    page(
        b"history",
        Session,
        b"the commands this session ran",
        &[b"history"],
        &[
            b"Numbers each command the session ran, oldest first, from 0. A",
            b"command typed with a space before it is not kept.",
        ],
        &[b"history | tail -n 5"],
    ),
    page(
        b"clear",
        Session,
        b"clear the screen",
        &[b"clear"],
        &[b"Clears the terminal. Ctrl-L does the same and keeps the line typed."],
        &[b"clear"],
    ),
    twin(
        page(
            b"help",
            Session,
            b"list the commands, or explain one",
            &[b"help", b"help NAME"],
            &[
                b"With no name, lists every command with what it does. With a name,",
                b"prints its page: how it is written, what it does, lines to try.",
            ],
            &[b"help", b"help seq"],
        ),
        b"man",
    ),
    twin(
        page(
            b"man",
            Session,
            b"explain a command",
            &[b"man NAME"],
            &[b"Prints NAME's page, as help NAME does."],
            &[b"man grep"],
        ),
        b"help",
    ),
    twin(
        page(
            b"commands",
            Session,
            b"list the commands",
            &[b"commands"],
            &[b"Another name for help with no name."],
            &[b"commands"],
        ),
        b"help",
    ),
    page(
        b"exit",
        Session,
        b"end the session",
        &[b"exit [STATUS]"],
        &[
            b"Ends the session with STATUS (0 if not given). Ctrl-D on an empty",
            b"line does the same.",
        ],
        &[b"exit", b"exit 3"],
    ),
    page(
        b"true",
        Session,
        b"succeed",
        &[b"true"],
        &[b"Does nothing, successfully."],
        &[b"while true; do ...; done"],
    ),
    page(
        b"false",
        Session,
        b"fail",
        &[b"false"],
        &[b"Does nothing, and fails."],
        &[b"false || echo failed"],
    ),
    // Filters
    page(
        b"grep",
        Filter,
        b"keep the lines holding a text",
        &[b"... | grep [-i] [-v] [-n] [-c] TEXT"],
        &[
            b"Keeps the lines that hold TEXT, as written: no patterns. -i ignores",
            b"case, -v keeps the lines that do not hold it, -n numbers them, -c",
            b"writes only how many.",
        ],
        &[b"ps | grep -i NSH", b"history | grep -c echo"],
    ),
    page(
        b"sort",
        Filter,
        b"sort the lines",
        &[b"... | sort [-n] [-r] [-u]"],
        &[
            b"Sorts the lines by their bytes; -n by their leading number, -r",
            b"backwards, -u keeping one of each.",
        ],
        &[b"seq 10 | sort -r -n"],
    ),
    page(
        b"uniq",
        Filter,
        b"drop repeated lines",
        &[b"... | uniq [-c]"],
        &[b"Drops each line equal to the one before; -c counts them."],
        &[b"echo a | uniq -c"],
    ),
    page(
        b"cut",
        Filter,
        b"one field of each line",
        &[b"... | cut [-d CHAR] [-f N]"],
        &[
            b"Keeps field N (1 if not given) of each line, fields split at CHAR",
            b"(a space if not given).",
        ],
        &[b"echo a:b:c | cut -d : -f 2"],
    ),
    page(
        b"nl",
        Filter,
        b"number the lines",
        &[b"... | nl"],
        &[b"Numbers each line from 1."],
        &[b"ps | nl"],
    ),
    page(
        b"wc",
        Filter,
        b"count lines, words and bytes",
        &[b"... | wc [-l] [-w] [-c]"],
        &[b"Counts the lines, words and bytes; -l, -w and -c each alone."],
        &[b"ps | wc -l"],
    ),
    page(
        b"head",
        Filter,
        b"the first lines",
        &[b"... | head [-n N]"],
        &[b"Keeps the first N lines (10 if not given)."],
        &[b"seq 100 | head -n 3"],
    ),
    page(
        b"tail",
        Filter,
        b"the last lines",
        &[b"... | tail [-n N]"],
        &[b"Keeps the last N lines (10 if not given)."],
        &[b"history | tail"],
    ),
    page(
        b"tac",
        Filter,
        b"the lines in reverse order",
        &[b"... | tac"],
        &[b"Writes the last line first."],
        &[b"seq 3 | tac"],
    ),
    page(
        b"rev",
        Filter,
        b"each line backwards",
        &[b"... | rev"],
        &[b"Writes each line's bytes in reverse."],
        &[b"echo nonos | rev"],
    ),
    // Control
    page(
        b"if",
        Control,
        b"run when a command succeeds",
        &[b"if COMMAND; then ...; [else ...;] fi"],
        &[
            b"Runs the then part when COMMAND succeeds, the else part when it",
            b"fails. Typed over several lines, Enter waits for fi.",
        ],
        &[b"if test 2 -lt 3; then echo yes; else echo no; fi"],
    ),
    page(
        b"then",
        Control,
        b"what an if runs when its command succeeds",
        &[b"if ...; then ...; fi"],
        &[b"Part of if."],
        &[b"help if"],
    ),
    page(
        b"else",
        Control,
        b"what an if runs when its command fails",
        &[b"if ...; then ...; else ...; fi"],
        &[b"Part of if."],
        &[b"help if"],
    ),
    page(
        b"fi",
        Control,
        b"the end of an if",
        &[b"if ...; then ...; fi"],
        &[b"Part of if."],
        &[b"help if"],
    ),
    page(
        b"for",
        Control,
        b"run for each word",
        &[b"for NAME in WORD...; do ...; done"],
        &[
            b"Sets NAME to each word in turn and runs the body. A line runs at most",
            b"100000 commands, loops included.",
        ],
        &[b"for h in nsh.front net.dns; do service $h; done"],
    ),
    page(
        b"in",
        Control,
        b"the words a for walks",
        &[b"for NAME in WORD...; do ...; done"],
        &[b"Part of for."],
        &[b"help for"],
    ),
    page(
        b"while",
        Control,
        b"run while a command succeeds",
        &[b"while COMMAND; do ...; done"],
        &[b"Runs the body while COMMAND succeeds, at most 10000 rounds."],
        &[b"while false; do echo never; done"],
    ),
    page(
        b"do",
        Control,
        b"the start of a loop's body",
        &[b"for ...; do ...; done", b"while ...; do ...; done"],
        &[b"Part of for and while."],
        &[b"help for"],
    ),
    page(
        b"done",
        Control,
        b"the end of a loop",
        &[b"for ...; do ...; done", b"while ...; do ...; done"],
        &[b"Part of for and while."],
        &[b"help while"],
    ),
];

/// The page for `name`.
pub fn find(name: &[u8]) -> Option<&'static Page> {
    PAGES.iter().find(|p| p.name == name)
}

/// What `name` does, in one line, for the completion menu.
pub fn summary(name: &[u8]) -> &'static [u8] {
    find(name).map_or(b"", |p| p.summary)
}

/// A flag and what it does.
pub type Flag = (&'static [u8], &'static [u8]);

/// The flags each command takes, with what each does, for Tab to offer
/// after a `-`. The proofs run every one of them.
pub const FLAGS: &[(&[u8], &[Flag])] = &[
    (
        b"grep",
        &[
            (b"-i", b"ignore case"),
            (b"-v", b"keep the lines without the text"),
            (b"-n", b"number the lines kept"),
            (b"-c", b"only how many lines"),
        ],
    ),
    (b"sort", &[(b"-n", b"by the leading number"), (b"-r", b"backwards"), (b"-u", b"one of each")]),
    (b"uniq", &[(b"-c", b"count each line")]),
    (b"cut", &[(b"-d", b"the character fields are split at"), (b"-f", b"the field to keep")]),
    (b"wc", &[(b"-l", b"lines only"), (b"-w", b"words only"), (b"-c", b"bytes only")]),
    (b"head", &[(b"-n", b"how many lines")]),
    (b"tail", &[(b"-n", b"how many lines")]),
    (b"hash", &[(b"-a", b"the algorithm: sha256 or sha512")]),
    (b"hex", &[(b"-d", b"decode hex back to text")]),
    (b"b64", &[(b"-d", b"decode base64 back to text")]),
    (
        b"test",
        &[
            (b"-eq", b"numbers equal"),
            (b"-ne", b"numbers differ"),
            (b"-lt", b"less than"),
            (b"-le", b"at most"),
            (b"-gt", b"greater than"),
            (b"-ge", b"at least"),
            (b"-n", b"the text is not empty"),
            (b"-z", b"the text is empty"),
        ],
    ),
];

/// The flags `name` takes.
pub fn flags(name: &[u8]) -> &'static [Flag] {
    FLAGS.iter().find(|(n, _)| *n == name).map_or(&[], |(_, f)| f)
}
