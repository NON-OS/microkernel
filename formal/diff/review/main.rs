// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

use review::frame::frame;
use std::io::BufRead;

fn hex(v: &[u8]) -> String {
    v.iter().map(|b| format!("{:02x}", b)).collect()
}

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let bytes: Vec<u8> = (0..line.len() / 2)
            .map(|i| u8::from_str_radix(&line[2 * i..2 * i + 2], 16).unwrap())
            .collect();
        match frame(&bytes) {
            Err(why) => println!("refused {}", format!("{:?}", why).to_lowercase()),
            Ok(f) => println!("{} {} {} {}", hex(f.head), hex(f.listing), hex(f.text), hex(f.sig)),
        }
    }
}
