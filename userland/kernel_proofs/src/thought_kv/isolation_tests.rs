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

//! Isolation, against a model that copies everything: thoughts forked,
//! written, grown and released at random, each holding the bytes it wrote
//! and nothing another wrote. The pages are one byte here; the rule only
//! says where a write goes, and these bytes stand for the contents of a page.

use super::kv_rule::{append, fork, release, write, Kv, Pool, Write};

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn view(kv: &Kv, mem: &[u8]) -> Vec<u8> {
    kv.pages().iter().map(|&p| mem[p as usize]).collect()
}

#[test]
fn no_thought_ever_sees_another_thoughts_write() {
    const PAGES: u32 = 256;
    for seed in 1..=64u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut pool = Pool::new(PAGES);
        let mut mem = vec![0u8; PAGES as usize];
        let mut live: Vec<(Kv, Vec<u8>)> = vec![(Kv::EMPTY, Vec::new())];
        for _ in 0..2_000 {
            let t = rng.next(live.len());
            match rng.next(4) {
                0 if live.len() < 24 => {
                    if let Ok(child) = fork(&mut pool, &live[t].0) {
                        let model = live[t].1.clone();
                        live.push((child, model));
                    }
                }
                1 => {
                    if let Ok(p) = append(&mut pool, &mut live[t].0) {
                        let b = rng.next(256) as u8;
                        mem[p as usize] = b;
                        live[t].1.push(b);
                    }
                }
                2 if !live[t].1.is_empty() => {
                    let i = rng.next(live[t].1.len());
                    let b = rng.next(256) as u8;
                    match write(&mut pool, &mut live[t].0, i) {
                        Ok(Write::InPlace(p)) => mem[p as usize] = b,
                        Ok(Write::Copy { from, to }) => {
                            mem[to as usize] = mem[from as usize];
                            mem[to as usize] = b;
                        }
                        Err(_) => continue,
                    }
                    live[t].1[i] = b;
                }
                3 if live.len() > 1 => {
                    let (kv, _) = live.swap_remove(t);
                    release(&mut pool, kv);
                }
                _ => {}
            }
            for (kv, model) in &live {
                assert_eq!(&view(kv, &mem), model, "seed {seed}");
            }
        }
        for (kv, _) in live.drain(..) {
            release(&mut pool, kv);
        }
        assert_eq!(pool.free_pages(), PAGES as usize, "seed {seed}: a page leaked");
    }
}
