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
//! The checks on a web server a report reaches, one after another, each
//! saying nothing when its fault is not there.

mod died;
mod dropped;
mod encoded;
mod lingered;
mod mixed;
mod pathless;
mod prefixed;
mod repeated;
mod waited;

use super::{
    blank, bodiless, bound, coded, handed, paged, parts, queried, routed, shaped, shared, status,
    stream, unsent,
};
use crate::tree::Change;

/// The notes of the checks on a web server the report reaches: an error
/// page of send_error, a second bind, a query split by hand, a route
/// compared with a path that holds a query, a path read one place off, a
/// socket whose every recv is one message, a 404 a client raises as
/// HTTPError, a request JSON parsed into no object, a request sent with
/// no body, data kept in the class of a handler, which every server
/// shares, an empty line read as the end of the stream, a handler
/// handed its server a second time, a status sent with no end to its
/// headers, a status the test did not want, a request never answered, and a request
/// sent twice that wants another answer the second time, and a run that
/// passed every test and did not end, a thread of the code that died, and a
/// handler that never reads the path it is asked, text sent where a
/// socket takes bytes, an input accepted that the test wants refused, and
/// an answer set and never sent, and text compared with bytes.
pub fn served(changes: &[Change], report: &str) -> String {
    let (page, bind) = (paged::paged(changes, report), bound::bound(changes, report));
    let (query, split) = (queried::queried(changes, report), parts::parts(changes, report));
    let (lines, found) = (stream::stream(changes, report), status::status(changes, report));
    let (shape, empty) = (shaped::shaped(changes, report), bodiless::bodiless(changes, report));
    let (routes, kept) = (routed::routed(changes, report), shared::shared(changes, report));
    let (ended, twice) = (blank::blank(changes, report), handed::handed(changes, report));
    let (open, wrong) = (unsent::unsent(changes, report), coded::coded(changes, report));
    page + &bind
        + &query
        + &routes
        + &split
        + &lines
        + &found
        + &shape
        + &empty
        + &kept
        + &ended
        + &twice
        + &open
        + &wrong
        + &waited::waited(changes, report)
        + &repeated::repeated(report)
        + &lingered::lingered(changes, report)
        + &died::died(changes, report)
        + &pathless::pathless(changes, report)
        + &encoded::encoded(changes, report)
        + &prefixed::prefixed(report)
        + &dropped::dropped(changes, report)
        + &mixed::mixed(changes)
}
