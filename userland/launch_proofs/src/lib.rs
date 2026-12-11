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

//! Host proofs for the capsule launch path.

#[cfg(test)]
#[path = "../../../src/kernel_core/process_spawn/capsule_spawn/launch_trace"]
mod launch_trace {
    pub(crate) mod line;
    pub(crate) mod phase;
    pub(crate) mod record;
    pub(crate) mod table;
}

#[cfg(test)]
mod trace_tests;

#[cfg(test)]
mod exit_tests;

#[cfg(test)]
#[path = "../../../src/security/admission_cache"]
mod admission_cache {
    pub(crate) mod key;
    pub(crate) mod table;
}

#[cfg(test)]
mod cache_tests;

// The clock page: the kernel layout and writer, libc reader, and the
// kernel millisecond scaling the reader must agree with.
#[cfg(test)]
#[path = "../../../src/sys/clock/page/layout.rs"]
mod clock_layout;
#[cfg(test)]
#[path = "../../libc/src/time/clock_page.rs"]
mod clock_reader;
#[cfg(test)]
#[path = "../../../src/sys/clock/core/scale.rs"]
mod clock_scale;
// The kernel date of an input post, which the compositor reading of the
// page must agree with to the nanosecond.
#[cfg(test)]
#[path = "../../../src/kernel_core/surface_registry/input_ring/posted_at.rs"]
mod posted_at;

#[cfg(test)]
mod clock_epoch_tests;
#[cfg(test)]
mod clock_ns_tests;
#[cfg(test)]
mod clock_tests;

// The bump of the admin push: the kernel bump and errno mapping, with the
// the clock page of kernel standing in as one test page.
#[cfg(test)]
#[path = "../../../src/sys"]
mod sys {
    pub(crate) mod clock {
        #[path = "../../../userland/launch_proofs/src/policy_bump_page.rs"]
        pub(crate) mod page;
    }
    pub(crate) mod policy {
        pub(crate) mod bump;
        pub(crate) mod push {
            mod error;
            pub(crate) use error::PolicyPushError;
        }
        pub(crate) use push::PolicyPushError;
    }
}
#[cfg(test)]
#[path = "../../../src/syscall/dispatch/router/admin"]
mod admin {
    mod errno;
    mod policy_push {
        mod map_err;
        #[path = "../../../../../../userland/launch_proofs/src/policy_bump_tests.rs"]
        mod policy_bump_tests;
    }
}
