// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words of the languages a person types in the Terminal, each the
//! program of a toolchain listing run by the Linux personality: `cc`, `gcc`
//! and `make` of the gcc image, `clang` of clang23, `cargo` and `rustc` of
//! rust, `go`, `node`, `npm` and `npx` of nodejs, `python` and `python3` of
//! python3. A word whose listing is installed runs as `linux --in IMAGE PROGRAM ARGS`;
//! one whose listing is not starts the market's install of it, which takes
//! the image from this machine's install medium first, says so in a line,
//! and runs the typed line by itself once the install says installed, if
//! the prompt is still empty; else it says the word is ready. Ctrl+C stops
//! the wait. Pure: the job that runs a word is in jobs/classify_tool.rs,
//! the wait in event/language_wait.rs.

/// (typed word, listing, program the personality runs).
pub const WORDS: &[(&[u8], &[u8], &[u8])] = &[
    (b"cc", b"linux.nonos-image-gcc", b"cc"),
    (b"gcc", b"linux.nonos-image-gcc", b"gcc"),
    (b"make", b"linux.nonos-image-gcc", b"make"),
    (b"clang", b"linux.nonos-image-clang23", b"clang"),
    (b"cargo", b"linux.nonos-image-rust", b"cargo"),
    (b"rustc", b"linux.nonos-image-rust", b"rustc"),
    (b"go", b"linux.nonos-image-go", b"go"),
    (b"node", b"linux.nonos-image-nodejs", b"node"),
    (b"npm", b"linux.nonos-image-nodejs", b"npm"),
    (b"npx", b"linux.nonos-image-nodejs", b"npx"),
    (b"python", b"linux.nonos-image-python3", b"python3"),
    (b"python3", b"linux.nonos-image-python3", b"python3"),
];

/// The listing and program of a typed word, None for any other word.
pub fn of(word: &[u8]) -> Option<(&'static [u8], &'static [u8])> {
    WORDS.iter().find(|(w, _, _)| *w == word).map(|(_, l, p)| (*l, *p))
}

/// The image word of a listing: `gcc` of `linux.nonos-image-gcc`, as
/// `linux --in` names an image.
pub fn image(listing: &[u8]) -> &[u8] {
    listing.strip_prefix(b"linux.nonos-image-").unwrap_or(listing)
}

/// The words the personality is given: `linux --in IMAGE`, the program,
/// then what the person typed after the word. The program runs inside its
/// image, in the listing's box and home, with the programs the image keeps
/// (capsule_linux terminal_launch/within.rs); named on its own, `make` and
/// `npm` were looked for alone and ran in no image.
pub fn argv<'a>(
    listing: &'a [u8],
    program: &'a [u8],
    rest: &[&'a [u8]],
) -> alloc::vec::Vec<&'a [u8]> {
    let mut out = alloc::vec::Vec::with_capacity(rest.len() + 4);
    out.extend_from_slice(&[&b"linux"[..], b"--in", image(listing), program]);
    out.extend_from_slice(rest);
    out
}

/// The line said when the install of `listing` starts for `word`.
pub fn installing(word: &[u8], listing: &[u8]) -> alloc::vec::Vec<u8> {
    let mut out = alloc::vec::Vec::with_capacity(160 + listing.len());
    out.extend_from_slice(word);
    out.extend_from_slice(b": installing ");
    out.extend_from_slice(listing);
    out.extend_from_slice(
        b" from this machine's install medium; on a live start what it unpacks stays in memory \
          until power off. The line runs once it is installed; Ctrl+C stops the wait",
    );
    out
}

/// A typed line waiting on the install of its word's listing.
pub struct Waiting {
    pub word: alloc::vec::Vec<u8>,
    pub listing: alloc::vec::Vec<u8>,
    pub line: alloc::vec::Vec<u8>,
    /// When the install is asked about next: once a second, as the market's
    /// own follow asks.
    pub due: i64,
}

/// What a waiting line does at a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The install goes on, or the prompt is busy with a program or a paste.
    Wait,
    /// Installed, and the prompt is empty: the line runs as if typed.
    Run,
    /// Installed, with something typed at the prompt: the word is ready.
    Ready,
    /// The install ended without it: the line does not run.
    Gone,
}

/// The next step of a waiting line: `installed` and `pending` the
/// install's stage, `busy` a program or a paste holding the prompt, and
/// `typing` a line being typed there.
pub fn next(installed: bool, pending: bool, busy: bool, typing: bool) -> Next {
    match (installed, pending) {
        (true, _) if busy => Next::Wait,
        (true, _) if typing => Next::Ready,
        (true, _) => Next::Run,
        (false, true) => Next::Wait,
        (false, false) => Next::Gone,
    }
}

/// What is said of a waiting line that does not run, by its `next`; None
/// for one that waits or runs.
pub fn said(w: &Waiting, next: Next) -> Option<alloc::vec::Vec<u8>> {
    let tail: &[u8] = match next {
        Next::Ready => b" is installed; the line waits in history: Up and Enter run it",
        Next::Gone => b" did not install, so the line did not run",
        Next::Wait | Next::Run => return None,
    };
    Some([&w.word[..], b": ", &w.listing[..], tail].concat())
}

/// What Ctrl+C says as it drops a waiting line.
pub fn dropped(w: &Waiting) -> alloc::vec::Vec<u8> {
    [&w.word[..], b": the line will not run; the install of ", &w.listing[..], b" goes on"].concat()
}

/// The line a language job leaves in the kernel log when it ends: the
/// listing and the program from WORDS and the exit status, never anything
/// typed, as `[TERM-OPEN]` names only a label. A booted run reads it to know
/// the word ran in its image and how it ended (tools/nonos_full_run).
pub fn ended(listing: &[u8], program: &[u8], status: i32) -> alloc::vec::Vec<u8> {
    let status = alloc::format!(" ended with status {status}\n");
    [&b"[TERM-LANG] "[..], listing, b": ", program, status.as_bytes()].concat()
}
