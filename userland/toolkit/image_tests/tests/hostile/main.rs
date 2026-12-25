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

//! Hostile inputs for the toolkit's decoders: TrueType faces and PNG, GIF,
//! BMP and JPEG files that are truncated, oversized or loop. Each one must
//! be refused or drawn without a panic, within a bounded heap and time, and
//! a refused picture leaves the plain placeholder in its box while refused
//! face data leaves text drawn in the built-in face.
//!
//! Every case is also a file under tests/hostile/corpus, read back from disk
//! and compared with what the builders here make, so the corpus is reviewed
//! as bytes and any file added there by hand is run too. After a builder
//! changes on purpose: HOSTILE_CORPUS=update cargo test --test hostile.

mod bits;
mod bmp;
mod check;
mod corpus;
mod fonts;
mod gif;
mod jpeg;
mod png;
mod sfnt;

use nonos_toolkit::image::shown::Kind;

/// What a case must come to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Want {
    /// Decoded: the picture, or text in the given face.
    Drawn,
    /// Refused: the placeholder, or text in the built-in face.
    Refused,
    /// Either, so long as neither panics nor outgrows its bounds.
    Any,
}

const KINDS: [(&str, Option<Kind>); 5] = [
    ("ttf", None),
    ("png", Some(Kind::Png)),
    ("gif", Some(Kind::Gif)),
    ("bmp", Some(Kind::Bmp)),
    ("jpeg", Some(Kind::Jpeg)),
];

fn cases(dir: &str) -> Vec<(&'static str, Vec<u8>, Want)> {
    match dir {
        "ttf" => fonts::cases(),
        "png" => png::cases(),
        "gif" => gif::cases(),
        "bmp" => bmp::cases(),
        _ => jpeg::cases(),
    }
}

fn run(dir: &str, name: &str, bytes: &[u8], want: Want) {
    let kind = KINDS.iter().find(|k| k.0 == dir).and_then(|k| k.1);
    match kind {
        Some(k) => check::picture(k, name, bytes, want),
        None => check::font(name, bytes, want),
    }
}

#[test]
fn corpus_is_what_the_builders_make() {
    for (dir, _) in KINDS {
        corpus::compare(dir, &cases(dir));
    }
}

/* Each named case, and every other file in its corpus directory. */
fn corpus_of(dir: &str) {
    let named = cases(dir);
    for (name, bytes, want) in &named {
        run(dir, name, bytes, *want);
    }
    for (name, bytes) in corpus::extra(dir, &named) {
        run(dir, &name, &bytes, Want::Any);
    }
}

/* The well-formed case cut short at every length, and with one byte
 * changed at every offset. */
fn cut_and_flip(dir: &str) {
    let base = cases(dir).into_iter().find(|c| c.0 == "base").expect("a base case").1;
    for n in 0..base.len() {
        run(dir, &format!("base cut at {n}"), &base[..n], Want::Any);
    }
    for i in 0..base.len() {
        for x in [0x00, 0xFF, base[i] ^ 0x80] {
            let mut d = base.clone();
            d[i] = x;
            run(dir, &format!("base byte {i} set to {x:#x}"), &d, Want::Any);
        }
    }
}

#[test]
fn hostile_fonts() {
    corpus_of("ttf");
    cut_and_flip("ttf");
}

#[test]
fn hostile_png() {
    corpus_of("png");
    cut_and_flip("png");
}

#[test]
fn hostile_gif() {
    corpus_of("gif");
    cut_and_flip("gif");
}

#[test]
fn hostile_bmp() {
    corpus_of("bmp");
    cut_and_flip("bmp");
}

#[test]
fn hostile_jpeg() {
    corpus_of("jpeg");
    cut_and_flip("jpeg");
}
