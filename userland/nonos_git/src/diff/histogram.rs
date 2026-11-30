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
//! The histogram diff, as git's xdiff runs it (`xhistogram.c`).
//!
//! git's merge machinery (merge-ort) diffs with this algorithm and no other,
//! so a merge result can only match git's when the diffs under it do. It
//! finds the longest run of lines that are rare on the old side, splits on
//! it, and recurses; a region whose common lines all occur more than 64
//! times is handed to the Myers diff instead (`fall_back_to_classic_diff`).
//! Lines are compared by class number, numbered in order of first appearance
//! over the old side then the new, as xdiff's classifier numbers them,
//! because the hash table's bucket order follows those numbers and decides
//! which of equal candidates is taken.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use super::myers;

const MAX_CHAIN_LENGTH: u32 = 64;

/// Why a histogram diff could not be made: one hash bucket held 64 distinct
/// lines, which xdiff also gives up on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooManyCollisions;

/// Mark the lines of `a` and `b` that the histogram diff removes and adds.
pub fn mark(a: &[u32], b: &[u32]) -> Result<(Vec<bool>, Vec<bool>), TooManyCollisions> {
    let mut rchg1 = vec![false; a.len()];
    let mut rchg2 = vec![false; b.len()];
    let mut env = Env { ha1: a, ha2: b, rchg1: &mut rchg1, rchg2: &mut rchg2 };
    histogram_diff(&mut env, 1, a.len() as u32, 1, b.len() as u32)?;
    Ok((rchg1, rchg2))
}

struct Env<'a> {
    ha1: &'a [u32],
    ha2: &'a [u32],
    rchg1: &'a mut [bool],
    rchg2: &'a mut [bool],
}

impl Env<'_> {
    /// Line `l` (1-based) of side 1 or 2.
    fn rec1(&self, l: u32) -> u32 {
        self.ha1[(l - 1) as usize]
    }
    fn rec2(&self, l: u32) -> u32 {
        self.ha2[(l - 1) as usize]
    }
}

#[derive(Clone, Copy, Default)]
struct Region {
    begin1: u32,
    end1: u32,
    begin2: u32,
    end2: u32,
}

struct Record {
    ptr: u32,
    cnt: u32,
    next: Option<usize>,
}

struct Index {
    records: Vec<Option<usize>>,
    arena: Vec<Record>,
    line_map: Vec<usize>,
    next_ptrs: Vec<u32>,
    table_bits: u32,
    ptr_shift: u32,
    cnt: u32,
    has_common: bool,
}

impl Index {
    /// xmacros.h `XDL_HASHLONG`: `(v + (v >> b)) & ((1 << b) - 1)`.
    fn hash(&self, ha: u32) -> usize {
        let v = u64::from(ha);
        ((v + (v >> self.table_bits)) & ((1u64 << self.table_bits) - 1)) as usize
    }
    fn next_ptr(&self, ptr: u32) -> u32 {
        self.next_ptrs[(ptr - self.ptr_shift) as usize]
    }
    fn cnt_at(&self, ptr: u32) -> u32 {
        self.arena[self.line_map[(ptr - self.ptr_shift) as usize]].cnt
    }
}

/// `xdl_hashbits`.
fn hashbits(size: u32) -> u32 {
    let (mut val, mut bits) = (1u64, 0u32);
    while val < u64::from(size) && bits < 32 {
        val <<= 1;
        bits += 1;
    }
    if bits == 0 {
        1
    } else {
        bits
    }
}

fn scan_a(
    env: &Env<'_>,
    index: &mut Index,
    line1: u32,
    count1: u32,
) -> Result<(), TooManyCollisions> {
    let end1 = line1 + count1 - 1;
    let mut ptr = end1;
    while line1 <= ptr {
        let tbl = index.hash(env.rec1(ptr));
        let mut rec = index.records[tbl];
        let mut chain_len = 0u32;
        let mut found = false;
        while let Some(r) = rec {
            if env.rec1(index.arena[r].ptr) == env.rec1(ptr) {
                let at = (ptr - index.ptr_shift) as usize;
                index.next_ptrs[at] = index.arena[r].ptr;
                index.arena[r].ptr = ptr;
                index.arena[r].cnt = index.arena[r].cnt.saturating_add(1);
                index.line_map[at] = r;
                found = true;
                break;
            }
            rec = index.arena[r].next;
            chain_len += 1;
        }
        if !found {
            if chain_len == MAX_CHAIN_LENGTH {
                return Err(TooManyCollisions);
            }
            let id = index.arena.len();
            index.arena.push(Record { ptr, cnt: 1, next: index.records[tbl] });
            index.records[tbl] = Some(id);
            index.line_map[(ptr - index.ptr_shift) as usize] = id;
        }
        ptr -= 1;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn try_lcs(
    env: &Env<'_>,
    index: &mut Index,
    lcs: &mut Region,
    b_ptr: u32,
    line1: u32,
    count1: u32,
    line2: u32,
    count2: u32,
) -> u32 {
    let end1 = line1 + count1 - 1;
    let end2 = line2 + count2 - 1;
    let mut b_next = b_ptr + 1;
    let mut rec = index.records[index.hash(env.rec2(b_ptr))];
    while let Some(r) = rec {
        rec = index.arena[r].next;
        if index.arena[r].cnt > index.cnt {
            if !index.has_common {
                index.has_common = env.rec1(index.arena[r].ptr) == env.rec2(b_ptr);
            }
            continue;
        }
        let mut as_ = index.arena[r].ptr;
        if env.rec1(as_) != env.rec2(b_ptr) {
            continue;
        }
        index.has_common = true;
        loop {
            let mut np = index.next_ptr(as_);
            let mut bs = b_ptr;
            let mut ae = as_;
            let mut be = bs;
            let mut rc = index.arena[r].cnt;
            while line1 < as_ && line2 < bs && env.rec1(as_ - 1) == env.rec2(bs - 1) {
                as_ -= 1;
                bs -= 1;
                if 1 < rc {
                    rc = rc.min(index.cnt_at(as_));
                }
            }
            while ae < end1 && be < end2 && env.rec1(ae + 1) == env.rec2(be + 1) {
                ae += 1;
                be += 1;
                if 1 < rc {
                    rc = rc.min(index.cnt_at(ae));
                }
            }
            if b_next <= be {
                b_next = be + 1;
            }
            if lcs.end1.wrapping_sub(lcs.begin1) < ae - as_ || rc < index.cnt {
                lcs.begin1 = as_;
                lcs.begin2 = bs;
                lcs.end1 = ae;
                lcs.end2 = be;
                index.cnt = rc;
            }
            if np == 0 {
                break;
            }
            let mut should_break = false;
            while np <= ae {
                np = index.next_ptr(np);
                if np == 0 {
                    should_break = true;
                    break;
                }
            }
            if should_break {
                break;
            }
            as_ = np;
        }
    }
    b_next
}

/// `find_lcs`: Ok(true) when the region should go to the Myers diff.
fn find_lcs(
    env: &Env<'_>,
    lcs: &mut Region,
    line1: u32,
    count1: u32,
    line2: u32,
    count2: u32,
) -> Result<bool, TooManyCollisions> {
    let table_bits = hashbits(count1);
    let mut index = Index {
        records: vec![None; 1usize << table_bits],
        arena: Vec::with_capacity(count1 as usize / 4 + 1),
        line_map: vec![0; count1 as usize],
        next_ptrs: vec![0; count1 as usize],
        table_bits,
        ptr_shift: line1,
        cnt: 0,
        has_common: false,
    };
    scan_a(env, &mut index, line1, count1)?;
    index.cnt = MAX_CHAIN_LENGTH + 1;
    let end2 = line2 + count2 - 1;
    let mut b_ptr = line2;
    while b_ptr <= end2 {
        b_ptr = try_lcs(env, &mut index, lcs, b_ptr, line1, count1, line2, count2);
    }
    Ok(index.has_common && MAX_CHAIN_LENGTH < index.cnt)
}

fn histogram_diff(
    env: &mut Env<'_>,
    mut line1: u32,
    mut count1: u32,
    mut line2: u32,
    mut count2: u32,
) -> Result<(), TooManyCollisions> {
    loop {
        if count1 == 0 && count2 == 0 {
            return Ok(());
        }
        if count1 == 0 {
            for l in line2..line2 + count2 {
                env.rchg2[(l - 1) as usize] = true;
            }
            return Ok(());
        }
        if count2 == 0 {
            for l in line1..line1 + count1 {
                env.rchg1[(l - 1) as usize] = true;
            }
            return Ok(());
        }
        let mut lcs = Region::default();
        let fall_back = find_lcs(env, &mut lcs, line1, count1, line2, count2)?;
        if fall_back {
            let s1 = (line1 - 1) as usize..(line1 - 1 + count1) as usize;
            let s2 = (line2 - 1) as usize..(line2 - 1 + count2) as usize;
            let (m1, m2) = myers::mark(&env.ha1[s1.clone()], &env.ha2[s2.clone()]);
            env.rchg1[s1].copy_from_slice(&m1);
            env.rchg2[s2].copy_from_slice(&m2);
            return Ok(());
        }
        if lcs.begin1 == 0 && lcs.begin2 == 0 {
            for l in line1..line1 + count1 {
                env.rchg1[(l - 1) as usize] = true;
            }
            for l in line2..line2 + count2 {
                env.rchg2[(l - 1) as usize] = true;
            }
            return Ok(());
        }
        histogram_diff(env, line1, lcs.begin1 - line1, line2, lcs.begin2 - line2)?;
        let end1 = line1 + count1 - 1;
        let end2 = line2 + count2 - 1;
        count1 = end1 - lcs.end1;
        line1 = lcs.end1 + 1;
        count2 = end2 - lcs.end2;
        line2 = lcs.end2 + 1;
    }
}
