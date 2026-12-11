// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

//! Host harness over src/thought/kv, built unchanged. Each input line is
//! `N;OPS`: a pool of N pages, then space-separated calls on the list of
//! thoughts: `s` (a new Kv::EMPTY), `fJ` (fork thought J, the child last),
//! `wJ.I` (write logical page I of thought J), `aJ` (append to thought J),
//! `rJ` (release thought J, removed from the list). After each call it
//! prints the result, the share count of each page, the free list in Vec
//! order and the pages of each thought. A line led by `q` is quiet: only its
//! last two calls are printed, for the directed MAX_SHARE case. Run.lean
//! prints the same from the Lean model.

extern crate alloc;

#[path = "../../../src/thought/kv/mod.rs"]
mod kv;

use kv::{append, fork, release, write, Kv, KvError, PageId, Pool, Write, MAX_SHARE};
use std::io::BufRead;

fn err(e: KvError) -> String {
    match e {
        KvError::Full => "full".into(),
        KvError::Shared => "shared".into(),
        KvError::Past => "past".into(),
    }
}

fn join(v: impl Iterator<Item = PageId>) -> String {
    v.map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn state(pool: &Pool, n: u32, ts: &[Kv]) -> String {
    let refs = join((0..n).map(|p| pool.shares(p) as u32));
    let free = join(pool.free.iter().copied());
    let ts: Vec<String> = ts.iter().map(|t| join(t.pages().iter().copied())).collect();
    format!("{}|{}|{}|{}", refs, free, pool.free_pages(), ts.join("/"))
}

fn main() {
    assert_eq!(MAX_SHARE, 65535);
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let quiet = line.starts_with('q');
        let (n, ops) = line.trim_start_matches('q').split_once(';').unwrap();
        let n: u32 = n.parse().unwrap();
        let mut pool = Pool::new(n);
        let mut ts: Vec<Kv> = Vec::new();
        let mut out = Vec::new();
        for op in ops.split(' ').filter(|o| !o.is_empty()) {
            let (c, rest) = op.split_at(1);
            let res = match c {
                "s" => {
                    ts.push(Kv::EMPTY);
                    "ok".to_string()
                }
                "f" => match fork(&mut pool, &ts[rest.parse::<usize>().unwrap()]) {
                    Ok(k) => {
                        ts.push(k);
                        "ok".to_string()
                    }
                    Err(e) => err(e),
                },
                "w" => {
                    let (j, i) = rest.split_once('.').unwrap();
                    let j: usize = j.parse().unwrap();
                    match write(&mut pool, &mut ts[j], i.parse().unwrap()) {
                        Ok(Write::InPlace(p)) => format!("in{}", p),
                        Ok(Write::Copy { from, to }) => format!("cp{}.{}", from, to),
                        Err(e) => err(e),
                    }
                }
                "a" => match append(&mut pool, &mut ts[rest.parse::<usize>().unwrap()]) {
                    Ok(q) => format!("ap{}", q),
                    Err(e) => err(e),
                },
                _ => {
                    release(&mut pool, ts.remove(rest.parse::<usize>().unwrap()));
                    "ok".to_string()
                }
            };
            out.push(if quiet { res } else { format!("{} {}", res, state(&pool, n, &ts)) });
        }
        if quiet {
            let k = out.len().saturating_sub(2);
            println!("{} {}", out[k..].join(" ; "), state(&pool, n, &ts));
        } else {
            println!("{}", out.join(" ; "));
        }
    }
}
