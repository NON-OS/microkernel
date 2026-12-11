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

//! A fixed 1024-bit RSA key, its primes found and checked outside this
//! crate (Miller-Rabin, 40 rounds), for the round-trip tests: the tests need
//! a real key, not the generator.

use crate::crypto::asymmetric::rsa::{BigUint, RsaPrivateKey, RsaPublicKey};

fn hex(s: &str) -> BigUint {
    BigUint::from_hex(s).expect("fixture hex")
}

pub(crate) fn key() -> (RsaPublicKey, RsaPrivateKey) {
    let n = concat!(
        "81b844e40a9d7448767f0fc70c5f6900cacfb8ba82b048977c87fb98c9093d13",
        "f1a0bf364c0e05cb9802834999a0bfbe7e9b8193388157e4290d01763ef78bb8",
        "f44c2ca84d1a34985c65b072e192e00a8b273978103cdbeee622c9e249b94dce",
        "6b420027b5d03b478a28fcf9f0fe461afa3ea4316eb3dde72127007c38025f25",
    );
    let sk = RsaPrivateKey {
        n: hex(n),
        e: hex("10001"),
        d: hex(concat!(
            "15cae137f658916a830dc196cd0b5256a1bbd7eaed7db4144f05814d1fa8ffab",
            "d4120f4d8de5652fd8efc322a03e9337eb8930718d329d93651a1c3ec3414f25",
            "98a3024f927f0c7bfe629639edef830e146c1bff75acbebf0c70ac269f0bb4bc",
            "bee0e10a68d8e60076877b617a1c9454cf8d1db5a0742b7be823ba0ee0bf29c1",
        )),
        p: hex(concat!(
            "feba20f9201a946bc1c4c4128515d0de08091e7e6dc1a0f33701a6ecfb85c079",
            "4933271a15f1a7ebc2668491de4901822b75f90e94503c71a09082423b3c467d",
        )),
        q: hex(concat!(
            "825e3814d01e0415d7ffd2764e98d85b2ac1d552c9f532cdaa34e2fc7c532de5",
            "c450fa2e1618bb3a01b4322a189cd7eee34b208a161a9f45850f8947bbced3c9",
        )),
        dp: hex(concat!(
            "5c6e63eaa278a2a4db623017dc4d07469a39dce3d9a5ea6676ee558926d7e8f8",
            "d9d402fb573d2246cd7aefde128001591fb62652e104a07a46de493609529ced",
        )),
        dq: hex(concat!(
            "1e643492b589a9ce25d29f8fb0f6f4c91c089fe072f0546d999646ac31977a85",
            "abe46cce3d9c7a5925788a9141b79ea734199976577cd150759a8f98477209f1",
        )),
        qinv: hex(concat!(
            "1d5771b5f60a7ffb3066e875cac8eb502d573bbd798a93acf788f8e92941c307",
            "75470a64d6c0524b81a6a6e4b774b6ce2a541abc10c70374c33bccb211bef91d",
        )),
        bits: 1024,
    };
    (RsaPublicKey { n: hex(n), e: hex("10001"), bits: 1024 }, sk)
}
