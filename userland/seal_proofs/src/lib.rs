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

//! Host proofs for the family seal of the kernel.

extern crate alloc;

#[cfg(test)]
mod arch;
#[cfg(test)]
mod errnos;
#[cfg(test)]
mod foreign;

// The rule of the kernel for values that cross its typed user copies; the kernel
// records included here implement it with `plain!`, and the usercopy stand-in
// re-exports it where the module of the kernel would.
#[cfg(test)]
#[path = "../../../src/usercopy/value_rules.rs"]
mod value_rules;
/// The launch of the Linux personality, followed into the seal (linux/mod.rs).
#[cfg(test)]
mod linux;
/// The path the live read takes its errnos by, as in the kernel.
#[cfg(test)]
mod syscall {
    pub(crate) mod microkernel {
        pub(crate) use crate::errnos;
        pub(crate) mod device_proof {
            pub(crate) mod gate {
                pub(crate) use crate::stand_in::device_secret_caller;
            }
        }
    }
}
/// The gate and the user copies the reads of the seal take, standing in.
#[cfg(test)]
mod stand_in;
#[cfg(test)]
pub(crate) mod sys {
    pub(crate) mod serial {
        pub(crate) fn println(_: &[u8]) {}
    }
}
#[cfg(test)]
pub(crate) use stand_in::usercopy;

