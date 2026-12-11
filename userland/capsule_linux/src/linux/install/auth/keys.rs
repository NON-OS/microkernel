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

//! The keys Alpine signs this build architecture indexes with, byte for
//! byte as the distribution publishes them in its alpine-keys package
//! (main/alpine-keys in aports, whose APKBUILD lists those of each architecture).
//! A key for another architecture is not trusted here.

use alloc::vec::Vec;

use super::base64::decode;

#[cfg(target_arch = "x86_64")]
const KEYS: [(&[u8], &[u8]); 3] = [
    (
        b"alpine-devel@lists.alpinelinux.org-4a6a0840.rsa.pub",
        include_bytes!(
            "../../../../keys/alpine/alpine-devel@lists.alpinelinux.org-4a6a0840.rsa.pub"
        ),
    ),
    (
        b"alpine-devel@lists.alpinelinux.org-5261cecb.rsa.pub",
        include_bytes!(
            "../../../../keys/alpine/alpine-devel@lists.alpinelinux.org-5261cecb.rsa.pub"
        ),
    ),
    (
        b"alpine-devel@lists.alpinelinux.org-6165ee59.rsa.pub",
        include_bytes!(
            "../../../../keys/alpine/alpine-devel@lists.alpinelinux.org-6165ee59.rsa.pub"
        ),
    ),
];

/// aarch64 two, from https://raw.githubusercontent.com/alpinelinux/aports/
/// master/main/alpine-keys/<name>. sha256: 58199dcc 73867d92083f2f8a
/// b899a26ccda7ef63dfaa0032a938620eda605558958a8041, 616ae350 d11f6b21c61b4274
/// e182eb888883a8ba8acdbf820dcc7a6d82a7d9fc2fd2836d. Each verifies the
/// signature on the aarch64 main index of Alpine: 58199dcc v3.10, v3.12 and
/// v3.14, 616ae350 v3.20. The same mirror copies of the three x86_64
/// keys are byte for byte the ones above.
#[cfg(target_arch = "aarch64")]
const KEYS: [(&[u8], &[u8]); 2] = [
    (
        b"alpine-devel@lists.alpinelinux.org-58199dcc.rsa.pub",
        include_bytes!(
            "../../../../keys/alpine/alpine-devel@lists.alpinelinux.org-58199dcc.rsa.pub"
        ),
    ),
    (
        b"alpine-devel@lists.alpinelinux.org-616ae350.rsa.pub",
        include_bytes!(
            "../../../../keys/alpine/alpine-devel@lists.alpinelinux.org-616ae350.rsa.pub"
        ),
    ),
];

/// The DER public key a signature entry names, if it is one trusted here.
pub fn spki(name: &[u8]) -> Option<Vec<u8>> {
    let (_, pem) = KEYS.iter().find(|(n, _)| *n == name)?;
    let body: Vec<u8> = pem
        .split(|&c| c == b'\n')
        .filter(|line| !line.starts_with(b"-----"))
        .flat_map(|line| line.iter().copied().filter(|c| !c.is_ascii_whitespace()))
        .collect();
    decode(&body)
}
