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

//! TLS over std's TcpStream: rustls with ring, its randomness from RDRAND,
//! its clock from std's SystemTime, against tools/std-tls/serve.py on the
//! host at QEMU's 10.0.2.2:4593. The client trusts one root, the std proof's
//! throwaway (tools/std-tls). A build compiles it in only under the
//! std-tls-chain feature, from src/tls_root.der, which generate.py writes on
//! the machine that runs the check; the tree holds no part of the chain, and
//! tools/nix/release_names.nix fails if any release capsule holds its names.

#[cfg(feature = "std-tls-chain")]
mod chain;
#[cfg(feature = "std-tls-chain")]
mod setup;

/// The check's outcome for the report; None when it said SKIP itself.
#[cfg(feature = "std-tls-chain")]
pub(super) fn run() -> Option<Result<String, String>> {
    chain::run().transpose()
}

/// A build without the root says so rather than passing.
#[cfg(not(feature = "std-tls-chain"))]
pub(super) fn run() -> Option<Result<String, String>> {
    println!(
        "NONOS spawn proof SKIP tls handshake: built without std-tls-chain, the locally generated root"
    );
    None
}
