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
//! The check of §4: a receipt or the seven steps of a proof bundle in order.
//! The first that fails is reported with its link and field, and every
//! step after it is marked not reached. Bytes that do not decode fail at
//! the link §2 refuses them in, and every step is marked not reached but
//! that one. A bare receipt passes a step whose artifacts are not given,
//! saying so in its notes; a proof bundle must carry every artifact its
//! links name, so a missing one fails its step.

use alloc::vec::Vec;

use nonos_receipt::{Bundle, Error, Link, Place, LINKS};

use crate::report::{Note, Report, Status, Step};
use crate::steps;
use crate::strict::{required, Mode};
use crate::why::Why;

fn at(e: &Error) -> (Link, &'static str) {
    let place = match e {
        Error::CutShort { at, .. } | Error::Closed { at, .. } | Error::Utf8 { at, .. } => *at,
        Error::TooLong { at, .. } | Error::Reserved(at) | Error::Leftover(at) => *at,
        // A link out of order is its own kind byte or the length before it:
        // the earlier of the two is named, so no failure lands after its byte.
        Error::Order { expected, .. } => {
            Place::Link(Link::at(usize::from(expected.kind()) - 1).unwrap_or(Link::Tests))
        }
        Error::BodyTooLong(expected) => Place::Link(*expected),
        Error::CommitLength(_) => Place::Link(Link::Source),
        _ => Place::Header,
    };
    let field = match e {
        Error::CutShort { field, .. } | Error::Closed { field, .. } => field,
        Error::Utf8 { field, .. } | Error::TooLong { field, .. } => field,
        _ => "format",
    };
    match place {
        Place::Link(l) => (l, field),
        // The header and the attachments are no link: the first step is.
        Place::Header | Place::Attachment(_) | Place::Attachments => (Link::Tests, field),
    }
}

fn unread(e: Error) -> Report {
    let (failed, field) = at(&e);
    let steps = LINKS.iter().map(|&link| Step {
        link,
        status: match link == failed {
            true => Status::Fail { field, why: Why::Format(e) },
            false => Status::NotReached,
        },
        notes: Vec::new(),
    });
    Report { steps: steps.collect(), receipt_id: None }
}

pub fn check(bytes: &[u8], mode: Mode) -> Report {
    let (bundle, chain) = match Bundle::decode(bytes) {
        Ok(b) => b,
        Err(e) => return unread(e),
    };
    let (r, a) = (&bundle.receipt, &bundle.attachments);
    let head = chain.head();
    let runs: [&dyn Fn() -> (Status, Vec<Note>); 7] = [
        &|| steps::tests(&r.tests, a),
        &|| steps::source(&r.source, a),
        &|| steps::build(&r.build, &r.source, a),
        &|| steps::proofs(&r.proofs, a),
        &|| steps::admission(&r.admission, a),
        &|| steps::results(&r.results, &r.tests, &r.build, a),
        &|| steps::quote(&r.quote, &r.admission, &head),
    ];
    let mut failed = false;
    let mut out = Vec::with_capacity(LINKS.len());
    for (link, run) in LINKS.iter().zip(runs) {
        let (status, notes) = match failed {
            true => (Status::NotReached, Vec::new()),
            false => required(run(), mode),
        };
        failed |= matches!(status, Status::Fail { .. });
        out.push(Step { link: *link, status, notes });
    }
    Report { steps: out, receipt_id: Some(chain.id()) }
}
