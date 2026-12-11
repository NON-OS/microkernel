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

//! A review and a key, as the tests write them.

use nonos_ed25519::KeyPair;
use nonos_review::Review;

pub fn key(seed: u8) -> KeyPair {
    KeyPair::from_seed([seed; 32])
}

pub fn review(kp: &KeyPair) -> Review {
    Review {
        stars: 4,
        release: [7; 32],
        receipt: [9; 32],
        written_at: 1_796_990_000,
        key: kp.public,
        listing: b"community.notes".to_vec(),
        text: "Quick to open.\nKeeps my notes local.".into(),
    }
}

pub fn signed(seed: u8) -> Vec<u8> {
    let kp = key(seed);
    nonos_review::sign(&review(&kp), &kp).expect("a valid review signs")
}
