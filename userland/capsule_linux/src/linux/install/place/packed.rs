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
//! Putting a package files into the store, under the Linux root.
//! A package files as one pack (nonos_linux_pack; the design note is
//! the package-pack design): every file it may write and the
//! trailer this machine mints beside each ELF, one store object however
//! many files. A market program held until its policy is bound stays a file
//! of its own (minted.rs): its binding writes beside it later, and a pack
//! does not change once it is in.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use nonos_linux_pack::Source;

use super::super::market::choose::lands_held;
use super::super::market::hold::anywhere;
use super::super::market::minted::{beside, TRAILER};
use super::super::member::piece::recorded;
use super::super::record::program::program_of;
use super::super::tar::{Entry, Kind};
use super::super::Why;
use super::entry::{allowed, one, Placed};
use super::source::{elf, src, vouched};
use crate::linux::file::visible;

/// What of a package went in: the path of every file, and how many of its held
/// programs the store would not take.
pub(super) struct Put {
    pub landed: Vec<Vec<u8>>,
    pub failed: usize,
}

/// The package files in as `name` pack; then its held programs, each
/// as a file. A member named twice is the later one, as a tar is read.
pub(super) fn place(entries: &[Entry], name: &str, held: bool) -> Result<Put, Why> {
    let mut files: BTreeMap<Vec<u8>, &Entry> = BTreeMap::new();
    let mut loose = Vec::new();
    let all = || entries.iter().filter(|e| matches!(e.kind, Kind::File));
    let pairs: Vec<(&[u8], &[u8])> = match held {
        true => all().map(|e| (e.name.as_slice(), e.body)).collect(),
        false => Vec::new(),
    };
    let bound = program_of(&pairs, name);
    for e in all() {
        // A piece is no program on its own: it goes in the pack whatever is held.
        let waits = held && lands_held(&e.name, bound, anywhere());
        match waits && elf(e) && e.piece.is_none() {
            true => loose.push(e),
            false if allowed(&e.name) => drop(files.insert(visible(b"/", &e.name), e)),
            false => {}
        }
    }
    let minted = |(at, e): (&Vec<u8>, &&Entry)| Some((beside(at, TRAILER), vouched(e.body)?));
    // A piece is not a program: its whole is vouched once it is in (whole.rs).
    let trailers: Vec<(Vec<u8>, Vec<u8>)> =
        files.iter().filter(|(_, e)| elf(e) && e.piece.is_none()).filter_map(minted).collect();
    let mut sources: Vec<Source> =
        files.iter().map(|(at, e)| Source { piece: e.piece, ..src(at, e.body) }).collect();
    sources.extend(trailers.iter().map(|(at, t)| src(at, t)));
    super::land::land(name, sources)?;
    for (at, _) in files.iter().filter(|(_, e)| e.piece.is_some()) {
        super::whole::vouch(at);
    }
    let landed = files.iter().map(|(at, e)| recorded(at, e.piece)).collect();
    let mut put = Put { landed, failed: 0 };
    for e in loose {
        match one(e, true) {
            Placed::Landed(at) => put.landed.push(at),
            Placed::Failed => put.failed += 1,
            Placed::Refused => {}
        }
    }
    Ok(put)
}
