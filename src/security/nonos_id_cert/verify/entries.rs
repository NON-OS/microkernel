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
//! Which trust-anchor signature entries a certificate may carry. Pure, and
//! proven on the host (kernel_proofs::id_cert_entries).
//!
//! Verification checks one entry for each algorithm the policy requires.
//! An entry it never checked was bytes the holder could change at will, and
//! each change gave the certificate a new hash and so a new PCR 14 body; 1025
//! of them broke the log until reboot (NKA-2026-091). Every entry must now
//! name a required algorithm, and no algorithm may appear twice, so every
//! byte of the entries is covered by a signature the policy checks.

/// Whether each of `entries` names an algorithm in `required` and none
/// names one an earlier entry named.
pub(crate) fn all_checked<A: PartialEq>(entries: &[A], required: &[A]) -> bool {
    entries.iter().enumerate().all(|(i, a)| required.contains(a) && !entries[..i].contains(a))
}
