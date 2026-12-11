// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

//! Host harness over src/thought/grant, built unchanged. Each input line is
//! `P;T;N;A;U;M;S`: parent labels, parent tools, parent network, asked
//! labels, asked tools, asked network, store labels (comma lists, any order,
//! repeats allowed). It prints the narrowed labels, tools and network, then
//! the indices `recall` keeps and the count it refuses, then `check` on the
//! narrowed grants (1 allowed, 0 refused) for Open and Recall of each store
//! label, Tool 0, 1, 31, 63, 64 and 255, and Network, and 1 when
//! `Grants::NONE` refuses the network. Run.lean prints the
//! same from the Lean definitions.

extern crate alloc;

#[path = "../../../src/thought/grant/mod.rs"]
mod grant;

use grant::{check, narrow, recall, Grants, Label, Recalled, Refusal, Request};
use std::io::BufRead;

fn list(s: &str) -> Vec<Label> {
    s.split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect()
}

fn join(v: &[u64]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split(';').collect();
        let p = Grants::new(list(f[0]), f[1].parse().unwrap(), f[2] == "1");
        let a = Grants::new(list(f[3]), f[4].parse().unwrap(), f[5] == "1");
        let n = narrow(&p, &a);
        let r: Recalled = recall(&n, &list(f[6]));
        let kept: Vec<u64> = r.kept.iter().map(|&i| i as u64).collect();
        let mut asks: Vec<Request> = Vec::new();
        for l in list(f[6]) {
            asks.push(Request::Open(l));
            asks.push(Request::Recall(l));
        }
        for t in [0u8, 1, 31, 63, 64, 255] {
            asks.push(Request::Tool(t));
        }
        asks.push(Request::Network);
        let none = check(&Grants::NONE, Request::Network).is_err() as u8;
        let bits: String = asks
            .iter()
            .map(|&q| match check(&n, q) {
                Ok(()) => '1',
                Err(Refusal(back)) if back == q => '0',
                Err(_) => 'x',
            })
            .collect();
        println!(
            "{};{};{};{};{};{};{}",
            join(n.labels()),
            n.tools,
            n.network as u8,
            join(&kept),
            r.refused,
            bits,
            none
        );
    }
}
