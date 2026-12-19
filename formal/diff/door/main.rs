// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

use door::link::{Addr, Door, Seen};
use door::MeshError;
use std::io::BufRead;

fn main() {
    let mut door = Door::default();
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let w: Vec<u8> = line.split(' ').map(|w| w.parse().unwrap()).collect();
        let (fresh, hops, addr) = (w[0], w[1], &w[2..]);
        if fresh == 1 {
            door = Door::default();
        }
        let from = match addr.len() {
            4 => Addr::V4(addr.try_into().unwrap()),
            _ => Addr::V6(addr.try_into().unwrap()),
        };
        let said = match door.admit(&Seen { from, hops }) {
            Ok(()) => "ok",
            Err(MeshError::OffLink) => "offlink",
            Err(MeshError::Other) => "other",
        };
        println!("{said}");
    }
}
