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

//! Prefix search over the pack index. Each query word matches every index
//! word it begins; a word of one character is ignored. A page must match
//! every query word. Its score is the summed weight of its matches, with an
//! exact word counted twice; ties go to the earlier page. A page opens at
//! its top when every query word is in its title, else at the heading where
//! a query word weighs most.

use alloc::vec;
use alloc::vec::Vec;

use super::cursor::Cursor;
use super::read::Pack;
use super::terms::{words, TITLE};

/// One search result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    pub page: usize,
    /// The heading to open at: 0 for the top, else the outline index plus one.
    pub heading: u32,
    pub score: u32,
}

impl Pack<'_> {
    /// The best `max` pages for a query.
    pub fn search(&self, query: &str, max: usize) -> Vec<Found> {
        let n = self.pages.len();
        let mut total: Option<Vec<u32>> = None;
        let mut best = vec![(0u32, 0u32); n];
        let mut titled = vec![true; n];
        for q in words(query) {
            let mut score = vec![0u32; n];
            let mut in_title = vec![false; n];
            let from = self.terms.partition_point(|t| t.0 < q.as_str());
            for &(word, a, b) in
                self.terms[from..].iter().take_while(|t| t.0.starts_with(q.as_str()))
            {
                let exact = if word == q { 2 } else { 1 };
                let mut c = Cursor::new(&self.buf[..b]);
                c.at = a;
                while c.at < b {
                    let (Some(page), Some(heading), Some(weight)) = (c.uint(), c.uint(), c.uint())
                    else {
                        break;
                    };
                    let (page, w) = (page as usize, weight * exact);
                    if page >= n {
                        break;
                    }
                    score[page] = score[page].saturating_add(w);
                    in_title[page] |= heading == 0 && weight >= TITLE;
                    if heading > 0 && w > best[page].1 {
                        best[page] = (heading, w);
                    }
                }
            }
            titled.iter_mut().zip(&in_title).for_each(|(t, &i)| *t &= i);
            total = Some(match total {
                None => score,
                Some(t) => t
                    .iter()
                    .zip(&score)
                    .map(|(&a, &b)| if a > 0 && b > 0 { a + b } else { 0 })
                    .collect(),
            });
        }
        let Some(total) = total else { return Vec::new() };
        let mut out: Vec<Found> = (0..n)
            .filter(|&i| total[i] > 0)
            .map(|i| Found {
                page: i,
                heading: if titled[i] { 0 } else { best[i].0 },
                score: total[i],
            })
            .collect();
        out.sort_by(|x, y| y.score.cmp(&x.score).then(x.page.cmp(&y.page)));
        out.truncate(max);
        out
    }
}
