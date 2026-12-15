// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

use bound::bound::Bound;
use std::io::BufRead;

fn main() {
    let mut b = Bound::default();
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut it = line.split(' ').map(|w| w.parse::<u64>().unwrap());
        let (peer, now) = (it.next().unwrap(), it.next().unwrap());
        let mut key = [0u8; 32];
        key[..8].copy_from_slice(&peer.to_le_bytes());
        println!("{}", u8::from(b.take(key, now)));
    }
}
