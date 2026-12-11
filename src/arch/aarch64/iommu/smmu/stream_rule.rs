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

//! One stream, one domain (NKA-2026-081). Two device addresses can resolve
//! to one StreamID (an iommu-map-mask that folds requester ids), and the
//! broker compares device addresses: attached to a second domain without
//! leaving the first, the stream sat in both lists and the two capsules
//! shared a translation context, and the detach of either one aborted the
//! the device of other. Pure, so the host proofs hold it.

/// Whether a domain other than slot `at` already holds stream `sid`, given
/// each live domain slot and streams.
pub(super) fn held_elsewhere<'a>(
    domains: impl IntoIterator<Item = (usize, &'a [u32])>,
    at: usize,
    sid: u32,
) -> bool {
    domains.into_iter().any(|(slot, streams)| slot != at && streams.contains(&sid))
}
