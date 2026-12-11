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

//! Proofs for nsh_attest. `build` makes a valid document, certificate,
//! registry and policy from one `Spec`; each test changes one field of the
//! spec and shows the check refuses with exactly the name the spec gives.

#![cfg(test)]

extern crate alloc;

mod build;
/// The document of the kernel and encoder, unchanged.
#[path = "../../../src/security/attest_doc/document.rs"]
pub mod kernel_document;
/// The hashes of the kernel, at the path its PCR 14 event builder names them.
#[path = "../../../src/crypto"]
pub mod crypto {
    // The wipes in the hash sources store through the kernel
    // barriers, compiled unchanged.
    #[allow(dead_code)]
    #[path = "util/constant_time/barriers.rs"]
    mod ct_barriers;
    #[allow(dead_code)]
    #[path = "util/constant_time/copy.rs"]
    mod ct_copy;
    use ct_barriers::{compiler_fence, volatile_write};
    pub(crate) mod constant_time {
        pub(crate) use super::ct_barriers::volatile_write;
        pub(crate) use super::ct_copy::volatile_fill;
    }
    pub mod hash {
        pub type Hash256 = [u8; 32];
        #[path = "unified/sha1_tpm.rs"]
        mod sha1_tpm;
        #[path = "unified/sha256.rs"]
        pub mod sha256_file;
        pub mod sha384;
        pub mod sha512;
        pub(crate) use sha1_tpm::tpm_bank_sha1;
        pub use sha256_file::sha256;
        pub use sha512::sha512;
    }
}
/// The PCR 14 event builder of the kernel, unchanged.
#[path = "../../../src/security/capsule_measure"]
pub mod kernel_measure {
    pub mod algs;
    pub mod declared;
    pub mod event;
    pub mod kind;
}
pub mod tests;
