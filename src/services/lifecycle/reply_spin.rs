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

//! Whether a round of a kernel caller's wait for a capsule's reply yields or
//! sleeps. Pure, so kernel_proofs holds it.
//!
//! The first FAST_ROUNDS rounds yield, as they always did: a capsule that
//! outranks the caller runs on the first of them. Past them, a caller on a
//! machine of one CPU sleeps at once, as it always did, since a yield there
//! never runs a capsule of lower rank. A caller on a machine of more than
//! one CPU keeps yielding for SPIN_NS from its request. A capsule on another
//! CPU usually answers within that. Sleeping, the caller's CPU halted, and
//! the reply had to wake it back with an interrupt to a halted CPU, a cost
//! a machine of one CPU never pays. Past SPIN_NS it sleeps as before, so a
//! slow request costs no more than SPIN_NS of yields.

/// How long, from its request, a caller on more than one CPU yields before
/// it sleeps.
pub const SPIN_NS: u64 = 50_000;

/// Whether round `round` of a wait sleeps (true) or yields (false), the
/// first `fast_rounds` yielding, `waited_ns` since the request was sent,
/// with `other_cpus` whether another CPU runs.
pub const fn sleeps(round: u32, fast_rounds: u32, waited_ns: u64, other_cpus: bool) -> bool {
    if round < fast_rounds {
        return false;
    }
    !(other_cpus && waited_ns < SPIN_NS)
}
