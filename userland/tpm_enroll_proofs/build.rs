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


//! The kernel's build stages the release policy key, which `device_secret`'s
//! `from_boot` and the owner module's name check of the floor pair read.
//! Here it is the test release key the live tests sign with, seed 7
//! (security/tpm/live/floor_release.rs, which pins that the two agree).

/// x || y of the P-256 key whose scalar is 32 bytes of 7.
const TEST_RELEASE_KEY: &str = concat!(
    "1e18532fd4754c02f3041d9c75ceb33b83ffd81ac7ce4fe882ccb1c98bc5896e",
    "a46c311c4e2ff40dd96a3653e6e45445d32dfe486eced75c7a90c6a18881c0a3",
);

fn main() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let key: Vec<u8> = (0..128)
        .step_by(2)
        .map(|i| u8::from_str_radix(&TEST_RELEASE_KEY[i..i + 2], 16).expect("hex"))
        .collect();
    std::fs::write(out.join("device_policy_p256.pub"), key).expect("stage key");
}
