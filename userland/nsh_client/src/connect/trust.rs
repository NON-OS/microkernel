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

//! Where `nsh` takes its trust in a fleet from: loose files and an address
//! the system resolves, or one signed `nsh-client-policy/1` file that names
//! the host and its addresses (docs/nsh/nsh-v1-client-policy.md).

use super::hex::hex;
use alloc::string::String;
use alloc::vec::Vec;

pub enum Trust {
    /// `--connect HOST:PORT --fleet HEX --authority FILE ... --releases
    /// FILE [--revoked-enrol FILE ...] --files-sha256 HEX`: the files are
    /// taken only when they hash to the pin (`files::pinned`).
    Files {
        connect: String,
        fleet: [u8; 16],
        authorities: Vec<String>,
        releases: String,
        revoked: Vec<String>,
        pin: [u8; 32],
    },
    /// `--policy FILE --anchor HEX --state DIR`: the signed file, the key
    /// id of the fleet policy key it must be signed by, and the directory
    /// that keeps the highest serial opened. No name is resolved.
    Signed { policy: String, anchor: [u8; 32], state: String },
}

/// The names each way takes, given once; `--authority` and
/// `--revoked-enrol` are the repeatable names of `Files`.
pub const FILES: [&str; 4] = ["--connect", "--fleet", "--releases", "--files-sha256"];
pub const SIGNED: [&str; 3] = ["--policy", "--anchor", "--state"];

/// The trust these arguments name: every name of one way and none of the
/// other, or None.
pub fn trust(
    get: impl Fn(&str) -> Option<String>,
    authorities: Vec<String>,
    revoked: Vec<String>,
) -> Option<Trust> {
    let files = FILES.iter().any(|n| get(n).is_some());
    let files = files || !authorities.is_empty() || !revoked.is_empty();
    let signed = SIGNED.iter().any(|n| get(n).is_some());
    match (files, signed) {
        (true, false) => Some(Trust::Files {
            connect: get("--connect")?,
            fleet: hex(&get("--fleet")?)?,
            authorities: Some(authorities).filter(|a| !a.is_empty())?,
            releases: get("--releases")?,
            revoked,
            pin: hex(&get("--files-sha256")?)?,
        }),
        (false, true) => Some(Trust::Signed {
            policy: get("--policy")?,
            anchor: hex(&get("--anchor")?)?,
            state: get("--state")?,
        }),
        _ => None,
    }
}
