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

// The kernel src/security, included into the crate root. The keyring, the
// TPM key error and the audit log stand in.
#[allow(clippy::all)]
#[path = "../../../src/security"]
pub mod security {
    pub use crate::stand_in::{audit, keyring_capsule};
    pub mod zerostate {
        pub mod volume_rule;
        pub use crate::stand_in::block_io::keeping;
    }
    pub mod tpm {
        pub use crate::stand_in::machine_key;
    }

    include!("mount_security_more.rs");
}
