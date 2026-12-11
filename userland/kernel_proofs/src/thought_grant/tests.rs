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

//! A grant set only narrows, every ungranted request is refused with what
//! it asked, and recall keeps exactly the granted records.

use super::grant_rule::{check, narrow, recall, Grants, Refusal, Request};

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
    fn grants(&mut self) -> Grants {
        let labels = (0..self.next(12)).map(|_| self.next(16)).collect();
        Grants::new(labels, self.next(u64::MAX), self.next(2) == 1)
    }
}

fn every_request() -> Vec<Request> {
    let mut v: Vec<Request> = (0..16).flat_map(|l| [Request::Open(l), Request::Recall(l)]).collect();
    v.extend((0..=70u8).map(Request::Tool));
    v.push(Request::Network);
    v
}

#[test]
fn a_narrowed_grant_allows_nothing_its_parent_refuses() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    for _ in 0..5_000 {
        let (parent, asked) = (rng.grants(), rng.grants());
        let child = narrow(&parent, &asked);
        for r in every_request() {
            if check(&child, r).is_ok() {
                assert!(check(&parent, r).is_ok() && check(&asked, r).is_ok(), "{r:?}");
            }
            if check(&parent, r).is_ok() && check(&asked, r).is_ok() {
                assert!(check(&child, r).is_ok(), "both allow {r:?}, so the child does");
            }
        }
        assert_eq!(narrow(&child, &asked), child, "narrowing again changes nothing");
    }
}

#[test]
fn an_ungranted_request_is_refused_with_what_it_asked() {
    let g = Grants::new(vec![7, 3, 7], 0b101, false);
    assert_eq!(g.labels(), &[3, 7], "sorted, repeats dropped");
    assert_eq!(check(&g, Request::Open(3)), Ok(()));
    assert_eq!(check(&g, Request::Recall(4)), Err(Refusal(Request::Recall(4))));
    assert_eq!(check(&g, Request::Tool(2)), Ok(()));
    assert_eq!(check(&g, Request::Tool(1)), Err(Refusal(Request::Tool(1))));
    assert_eq!(check(&g, Request::Tool(200)), Err(Refusal(Request::Tool(200))));
    assert_eq!(check(&g, Request::Network), Err(Refusal(Request::Network)));
    for r in every_request() {
        assert_eq!(check(&Grants::NONE, r), Err(Refusal(r)), "nothing by default");
    }
}

#[test]
fn recall_keeps_exactly_the_granted_records() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for _ in 0..2_000 {
        let g = rng.grants();
        let store: Vec<u64> = (0..rng.next(300)).map(|_| rng.next(20)).collect();
        let r = recall(&g, &store);
        assert_eq!(r.kept.len() + r.refused, store.len());
        assert!(r.kept.windows(2).all(|w| w[0] < w[1]), "store order");
        for (i, &l) in store.iter().enumerate() {
            assert_eq!(r.kept.contains(&i), g.covers(l), "record {i}, label {l}");
        }
    }
}

#[test]
fn a_thought_granted_one_project_recalls_nothing_else() {
    let project_a = 1;
    let store = [1, 2, 3, 1, 9, 2, 1];
    let g = Grants::new(vec![project_a], 0, false);
    let r = recall(&g, &store);
    assert_eq!(r.kept, vec![0, 3, 6]);
    assert_eq!(r.refused, 4);
}
