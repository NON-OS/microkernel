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

//! Why a record, or a step of the store or of reconciliation, is refused.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Bytes that end early, or hold more than their lengths say.
    Length,
    /// Not a world record, or a kind or version this reader does not take.
    Shape,
    /// A field out of its bounds: an id, an address, a shape too long.
    Bounds,
    /// A signature that is not that of the publisher.
    Signature,
    /// Past its expiry, or an expiry further off than its kind allows.
    Expired,
    /// A listing id that is not its publisher key for its app id.
    ListingId,
    /// A seq at or below the one held: an old record coming back.
    Stale,
    /// A listing under a tombstone of the same or a higher seq.
    Delisted,
    /// More than a publisher may hold or send.
    Limit,
}
