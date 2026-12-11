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
//! Why bytes are not an NRC v1 receipt or bundle. Each refusal names where
//! it is: the header, a link and its field, or an attachment.

use crate::link::Link;

/// Where in the bytes a refusal sits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Header,
    Link(Link),
    Attachment(u16),
    /// Between attachments, before a head says which one it is.
    Attachments,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// The bytes end before `field` does.
    CutShort { at: Place, field: &'static str },
    /// Not NONOSRCP.
    Magic,
    /// A version this reader does not know.
    Version(u16),
    /// A link count other than 7.
    LinkCount(u16),
    /// A reserved field that is not zero.
    Reserved(Place),
    /// A link of another kind where `expected` must be: out of order,
    /// missing or repeated.
    Order { expected: Link, found: u16 },
    /// A body longer than MAX_BODY.
    BodyTooLong(Link),
    /// Bytes left in a body once its fields are read.
    Leftover(Place),
    /// Bytes after link 7 in a receipt that is not a bundle.
    Trailing,
    /// A closed value outside its set.
    Closed { at: Place, field: &'static str, value: u8 },
    /// A text field that is not UTF-8.
    Utf8 { at: Place, field: &'static str },
    /// A text, cert, count or list past its limit.
    TooLong { at: Place, field: &'static str },
    /// A commit whose length is not the one its vcs fixes.
    CommitLength(usize),
    /// An attachment kind the bundle does not list.
    AttachmentKind(u16),
    /// A once-only attachment given twice.
    AttachmentRepeated(u16),
    /// Files of an attachment out of path byte order, or a path twice.
    PathOrder { kind: u16 },
}
