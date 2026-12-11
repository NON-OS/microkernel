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
//! A whole receipt: the seven bodies, encoded in kind order and read back
//! only when every byte is where §2 puts it.

use alloc::vec::Vec;

use crate::body::{Admission, Build, Proofs, Quote, Results, Source, Tests};
use crate::error::{Error, Place};
use crate::frame::{header_bytes, link_head, split, Frame};
use crate::link::Link;
use crate::read::Reader;
use crate::write::Writer;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Receipt {
    pub tests: Tests,
    pub source: Source,
    pub build: Build,
    pub proofs: Proofs,
    pub admission: Admission,
    pub results: Results,
    pub quote: Quote,
}

/// `link` body in the frame, read whole by `read`.
fn body<'a, T>(
    f: &Frame<'a>,
    link: Link,
    read: fn(&mut Reader<'a>) -> Result<T, Error>,
) -> Result<T, Error> {
    let raw = f
        .links
        .get(usize::from(link.kind()) - 1)
        .ok_or(Error::Order { expected: link, found: 0 })?;
    let mut r = Reader::new(raw.body, Place::Link(link));
    let value = read(&mut r)?;
    r.end(value)
}

impl Receipt {
    /// The receipt the frame holds; what follows link 7 is that of the caller.
    pub fn of(f: &Frame<'_>) -> Result<Receipt, Error> {
        Ok(Receipt {
            tests: body(f, Link::Tests, Tests::read)?,
            source: body(f, Link::Source, Source::read)?,
            build: body(f, Link::Build, Build::read)?,
            proofs: body(f, Link::Proofs, Proofs::read)?,
            admission: body(f, Link::Admission, Admission::read)?,
            results: body(f, Link::Results, Results::read)?,
            quote: body(f, Link::Quote, Quote::read)?,
        })
    }

    /// A receipt alone: nothing may follow link 7.
    pub fn decode(bytes: &[u8]) -> Result<Receipt, Error> {
        let f = split(bytes)?;
        let receipt = Receipt::of(&f)?;
        match f.rest.is_empty() {
            true => Ok(receipt),
            false => Err(Error::Trailing),
        }
    }

    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let mut out = header_bytes().to_vec();
        let mut w = Writer::new(Place::Link(Link::Tests));
        self.tests.write(&mut w)?;
        append(&mut out, Link::Tests, w)?;
        let mut w = Writer::new(Place::Link(Link::Source));
        self.source.write(&mut w)?;
        append(&mut out, Link::Source, w)?;
        let mut w = Writer::new(Place::Link(Link::Build));
        self.build.write(&mut w)?;
        append(&mut out, Link::Build, w)?;
        let mut w = Writer::new(Place::Link(Link::Proofs));
        self.proofs.write(&mut w)?;
        append(&mut out, Link::Proofs, w)?;
        let mut w = Writer::new(Place::Link(Link::Admission));
        self.admission.write(&mut w)?;
        append(&mut out, Link::Admission, w)?;
        let mut w = Writer::new(Place::Link(Link::Results));
        self.results.write(&mut w)?;
        append(&mut out, Link::Results, w)?;
        let mut w = Writer::new(Place::Link(Link::Quote));
        self.quote.write(&mut w)?;
        append(&mut out, Link::Quote, w)?;
        Ok(out)
    }
}

/// Link `link` head and the body `w` wrote.
fn append(out: &mut Vec<u8>, link: Link, w: Writer) -> Result<(), Error> {
    out.extend_from_slice(&link_head(link, w.out.len())?);
    out.extend_from_slice(&w.out);
    Ok(())
}
