// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words of the languages a person types in the Terminal, each the
//! program of a toolchain listing run by the Linux personality: `cc`, `gcc`
//! and `make` of the gcc image, `clang` of clang23, `cargo` and `rustc` of
//! rust, `go`, `node`, `npm` and `npx` of nodejs, `python` and `python3` of
//! python3. A word whose listing is installed runs as `linux PROGRAM ARGS`;
//! one whose listing is not starts the market's install of it, which takes
//! the image from this machine's install medium first, says so in a line,
//! and asks the word to be typed again once the install says installed.
//! Pure: the job that runs a word is in jobs/classify_tool.rs.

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

/// The words the personality is given: `linux`, the program, then what the
/// person typed after the word.
pub fn argv<'a>(program: &'a [u8], rest: &[&'a [u8]]) -> alloc::vec::Vec<&'a [u8]> {
    let mut out = alloc::vec::Vec::with_capacity(rest.len() + 2);
    out.push(&b"linux"[..]);
    out.push(program);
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
          until power off. Type it again once it says installed",
    );
    out
}
