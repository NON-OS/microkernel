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

//! What a kernel that may not start is refused for, one reason, in the order
//! the checks stand on each other. Pure: boot_proofs runs it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelFault {
    /// Its trailer holds no STARK this loader takes, so nothing else about
    /// the file is looked at.
    NoStark,
    /// It carries no signature: a bare kernel, or a file cut short.
    NotSigned,
    BadSignature,
    /// Signed well, but its proof does not hold.
    NotAttested,
}

/// The first of them, or `None` for a kernel that passed them all.
pub const fn first_fault(
    lacks_stark: bool,
    signature_present: bool,
    signature_valid: bool,
    attested: bool,
) -> Option<KernelFault> {
    if lacks_stark {
        Some(KernelFault::NoStark)
    } else if !signature_present {
        Some(KernelFault::NotSigned)
    } else if !signature_valid {
        Some(KernelFault::BadSignature)
    } else if !attested {
        Some(KernelFault::NotAttested)
    } else {
        None
    }
}
