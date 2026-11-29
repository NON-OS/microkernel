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
//! Which lines changed, chosen the way git's xdiff chooses them.
//!
//! git's default diff is not a textbook shortest edit. Before the search it
//! drops the common ends (`xdl_trim_ends`) and takes out lines the other side
//! never has, or has so often that they cannot anchor anything
//! (`xdl_cleanup_records`, `xdl_clean_mmatch`). The search itself
//! (`xdl_recs_cmp`, `xdl_split`) is Myers' from both ends, with xdiff's own
//! order of preference between equal paths, and it gives up on minimality for
//! a large edit once a long common run is found or a cost is passed. Which of
//! several equal answers comes out decides what `git diff` prints, so this
//! follows those steps and constants exactly. The marks it leaves are
//! xdiff's `rchg`: a line marked on the old side was removed, on the new
//! side added.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

/// xdiff's constants (xdiffi.h, xprepare.c).
const XDL_MAX_COST_MIN: isize = 256;
const XDL_HEUR_MIN_COST: isize = 256;
const XDL_SNAKE_CNT: isize = 20;
const XDL_K_HEUR: isize = 4;
const XDL_MAX_EQLIMIT: isize = 1024;
const XDL_SIMSCAN_WINDOW: isize = 100;
const XDL_KPDIS_RUN: isize = 4;
const LINE_MAX: isize = isize::MAX;

/// `xdl_bogosqrt`: a power of two near the square root.
fn bogosqrt(mut n: isize) -> isize {
    let mut i = 1;
    while n > 0 {
        i <<= 1;
        n >>= 2;
    }
    i
}

/// Mark the lines of `a` and `b` (each line its class number, equal lines
/// equal numbers) that git's diff removes and adds.
pub fn mark(a: &[u32], b: &[u32]) -> (Vec<bool>, Vec<bool>) {
    let n1 = a.len();
    let n2 = b.len();
    let mut rchg1 = vec![false; n1];
    let mut rchg2 = vec![false; n2];

    // xdl_trim_ends: the common head and tail take no part.
    let lim = n1.min(n2);
    let mut start = 0;
    while start < lim && a[start] == b[start] {
        start += 1;
    }
    let mut tail = 0;
    while tail < lim - start && a[n1 - 1 - tail] == b[n2 - 1 - tail] {
        tail += 1;
    }
    let (dend1, dend2) = (n1 as isize - tail as isize - 1, n2 as isize - tail as isize - 1);

    // How often each class occurs on each side, over the whole file.
    let classes = a.iter().chain(b).copied().max().map_or(0, |m| m as usize + 1);
    let mut len1 = vec![0isize; classes];
    let mut len2 = vec![0isize; classes];
    a.iter().for_each(|&c| len1[c as usize] += 1);
    b.iter().for_each(|&c| len2[c as usize] += 1);

    // xdl_cleanup_records.
    let dis1 = discards(a, start as isize, dend1, &len2, bogosqrt(n1 as isize));
    let dis2 = discards(b, start as isize, dend2, &len1, bogosqrt(n2 as isize));
    let (rindex1, ha1) = keep(a, start as isize, dend1, &dis1, &mut rchg1);
    let (rindex2, ha2) = keep(b, start as isize, dend2, &dis2, &mut rchg2);

    let ndiags = (ha1.len() + ha2.len() + 3) as isize;
    let mut mxcost = bogosqrt(ndiags);
    if mxcost < XDL_MAX_COST_MIN {
        mxcost = XDL_MAX_COST_MIN;
    }
    let mut kv = Kv {
        f: vec![0; ndiags as usize],
        b: vec![0; ndiags as usize],
        off: ha2.len() as isize + 1,
    };
    let mut sides = Sides {
        ha1: &ha1,
        ha2: &ha2,
        rindex1: &rindex1,
        rindex2: &rindex2,
        rchg1: &mut rchg1,
        rchg2: &mut rchg2,
    };
    recs_cmp(&mut sides, 0, ha1.len() as isize, 0, ha2.len() as isize, &mut kv, false, mxcost);
    (rchg1, rchg2)
}

/// Per line in `[start, dend]`: 0 when the other side never has it, 2 when it
/// has it so often it cannot anchor (at least `mlim`, capped), else 1.
fn discards(lines: &[u32], start: isize, dend: isize, other: &[isize], mlim: isize) -> Vec<u8> {
    let mlim = mlim.min(XDL_MAX_EQLIMIT);
    let mut dis = vec![0u8; lines.len() + 1];
    let mut i = start;
    while i <= dend {
        let nm = other[lines[i as usize] as usize];
        dis[i as usize] = if nm == 0 {
            0
        } else if nm >= mlim {
            2
        } else {
            1
        };
        i += 1;
    }
    dis
}

/// The lines the search sees, with their place in the file; the rest of
/// `[start, dend]` is marked changed now.
fn keep(
    lines: &[u32],
    start: isize,
    dend: isize,
    dis: &[u8],
    rchg: &mut [bool],
) -> (Vec<usize>, Vec<u32>) {
    let mut rindex = Vec::new();
    let mut ha = Vec::new();
    let mut i = start;
    while i <= dend {
        let d = dis[i as usize];
        if d == 1 || (d == 2 && !clean_mmatch(dis, i, start, dend)) {
            rindex.push(i as usize);
            ha.push(lines[i as usize]);
        } else {
            rchg[i as usize] = true;
        }
        i += 1;
    }
    (rindex, ha)
}

/// `xdl_clean_mmatch`: whether a many-times-matched line sits among lines
/// that mostly match nothing, and so should be taken out too.
fn clean_mmatch(dis: &[u8], i: isize, mut s: isize, mut e: isize) -> bool {
    if i - s > XDL_SIMSCAN_WINDOW {
        s = i - XDL_SIMSCAN_WINDOW;
    }
    if e - i > XDL_SIMSCAN_WINDOW {
        e = i + XDL_SIMSCAN_WINDOW;
    }
    let (mut rdis0, mut rpdis0) = (0isize, 1isize);
    let mut r = 1;
    while i - r >= s {
        match dis[(i - r) as usize] {
            0 => rdis0 += 1,
            2 => rpdis0 += 1,
            _ => break,
        }
        r += 1;
    }
    if rdis0 == 0 {
        return false;
    }
    let (mut rdis1, mut rpdis1) = (0isize, 1isize);
    r = 1;
    while i + r <= e {
        match dis[(i + r) as usize] {
            0 => rdis1 += 1,
            2 => rpdis1 += 1,
            _ => break,
        }
        r += 1;
    }
    if rdis1 == 0 {
        return false;
    }
    rdis1 += rdis0;
    rpdis1 += rpdis0;
    rpdis1 * XDL_KPDIS_RUN < rpdis1 + rdis1
}

struct Sides<'a> {
    ha1: &'a [u32],
    ha2: &'a [u32],
    rindex1: &'a [usize],
    rindex2: &'a [usize],
    rchg1: &'a mut [bool],
    rchg2: &'a mut [bool],
}

/// The forward and backward furthest points per diagonal, indexed from `off`.
struct Kv {
    f: Vec<isize>,
    b: Vec<isize>,
    off: isize,
}

impl Kv {
    fn f(&self, d: isize) -> isize {
        self.f[(d + self.off) as usize]
    }
    fn b(&self, d: isize) -> isize {
        self.b[(d + self.off) as usize]
    }
    fn set_f(&mut self, d: isize, v: isize) {
        self.f[(d + self.off) as usize] = v;
    }
    fn set_b(&mut self, d: isize, v: isize) {
        self.b[(d + self.off) as usize] = v;
    }
}

struct Split {
    i1: isize,
    i2: isize,
    min_lo: bool,
    min_hi: bool,
}

/// `xdl_recs_cmp`.
#[allow(clippy::too_many_arguments)]
fn recs_cmp(
    s: &mut Sides<'_>,
    mut off1: isize,
    mut lim1: isize,
    mut off2: isize,
    mut lim2: isize,
    kv: &mut Kv,
    need_min: bool,
    mxcost: isize,
) {
    let (ha1, ha2) = (s.ha1, s.ha2);
    while off1 < lim1 && off2 < lim2 && ha1[off1 as usize] == ha2[off2 as usize] {
        off1 += 1;
        off2 += 1;
    }
    while off1 < lim1 && off2 < lim2 && ha1[(lim1 - 1) as usize] == ha2[(lim2 - 1) as usize] {
        lim1 -= 1;
        lim2 -= 1;
    }
    if off1 == lim1 {
        for k in off2..lim2 {
            s.rchg2[s.rindex2[k as usize]] = true;
        }
    } else if off2 == lim2 {
        for k in off1..lim1 {
            s.rchg1[s.rindex1[k as usize]] = true;
        }
    } else {
        let spl = split(ha1, off1, lim1, ha2, off2, lim2, kv, need_min, mxcost);
        recs_cmp(s, off1, spl.i1, off2, spl.i2, kv, spl.min_lo, mxcost);
        recs_cmp(s, spl.i1, lim1, spl.i2, lim2, kv, spl.min_hi, mxcost);
    }
}

/// `xdl_split`.
#[allow(clippy::too_many_arguments)]
fn split(
    ha1: &[u32],
    off1: isize,
    lim1: isize,
    ha2: &[u32],
    off2: isize,
    lim2: isize,
    kv: &mut Kv,
    need_min: bool,
    mxcost: isize,
) -> Split {
    let h1 = |i: isize| ha1[i as usize];
    let h2 = |i: isize| ha2[i as usize];
    let dmin = off1 - lim2;
    let dmax = lim1 - off2;
    let fmid = off1 - off2;
    let bmid = lim1 - lim2;
    let odd = (fmid - bmid) & 1 != 0;
    let (mut fmin, mut fmax) = (fmid, fmid);
    let (mut bmin, mut bmax) = (bmid, bmid);
    kv.set_f(fmid, off1);
    kv.set_b(bmid, lim1);

    let mut ec: isize = 1;
    loop {
        let mut got_snake = false;
        if fmin > dmin {
            fmin -= 1;
            kv.set_f(fmin - 1, -1);
        } else {
            fmin += 1;
        }
        if fmax < dmax {
            fmax += 1;
            kv.set_f(fmax + 1, -1);
        } else {
            fmax -= 1;
        }
        let mut d = fmax;
        while d >= fmin {
            let mut i1 = if kv.f(d - 1) >= kv.f(d + 1) { kv.f(d - 1) + 1 } else { kv.f(d + 1) };
            let prev1 = i1;
            let mut i2 = i1 - d;
            while i1 < lim1 && i2 < lim2 && h1(i1) == h2(i2) {
                i1 += 1;
                i2 += 1;
            }
            if i1 - prev1 > XDL_SNAKE_CNT {
                got_snake = true;
            }
            kv.set_f(d, i1);
            if odd && bmin <= d && d <= bmax && kv.b(d) <= i1 {
                return Split { i1, i2, min_lo: true, min_hi: true };
            }
            d -= 2;
        }

        if bmin > dmin {
            bmin -= 1;
            kv.set_b(bmin - 1, LINE_MAX);
        } else {
            bmin += 1;
        }
        if bmax < dmax {
            bmax += 1;
            kv.set_b(bmax + 1, LINE_MAX);
        } else {
            bmax -= 1;
        }
        d = bmax;
        while d >= bmin {
            let mut i1 = if kv.b(d - 1) < kv.b(d + 1) { kv.b(d - 1) } else { kv.b(d + 1) - 1 };
            let prev1 = i1;
            let mut i2 = i1 - d;
            while i1 > off1 && i2 > off2 && h1(i1 - 1) == h2(i2 - 1) {
                i1 -= 1;
                i2 -= 1;
            }
            if prev1 - i1 > XDL_SNAKE_CNT {
                got_snake = true;
            }
            kv.set_b(d, i1);
            if !odd && fmin <= d && d <= fmax && i1 <= kv.f(d) {
                return Split { i1, i2, min_lo: true, min_hi: true };
            }
            d -= 2;
        }

        if need_min {
            ec += 1;
            continue;
        }

        if got_snake && ec > XDL_HEUR_MIN_COST {
            let mut best = 0;
            let mut found = (0, 0);
            d = fmax;
            while d >= fmin {
                let dd = if d > fmid { d - fmid } else { fmid - d };
                let i1 = kv.f(d);
                let i2 = i1 - d;
                let v = (i1 - off1) + (i2 - off2) - dd;
                if v > XDL_K_HEUR * ec
                    && v > best
                    && off1 + XDL_SNAKE_CNT <= i1
                    && i1 < lim1
                    && off2 + XDL_SNAKE_CNT <= i2
                    && i2 < lim2
                {
                    let mut k = 1;
                    while h1(i1 - k) == h2(i2 - k) {
                        if k == XDL_SNAKE_CNT {
                            best = v;
                            found = (i1, i2);
                            break;
                        }
                        k += 1;
                    }
                }
                d -= 2;
            }
            if best > 0 {
                return Split { i1: found.0, i2: found.1, min_lo: true, min_hi: false };
            }
            best = 0;
            d = bmax;
            while d >= bmin {
                let dd = if d > bmid { d - bmid } else { bmid - d };
                let i1 = kv.b(d);
                let i2 = i1 - d;
                let v = (lim1 - i1) + (lim2 - i2) - dd;
                if v > XDL_K_HEUR * ec
                    && v > best
                    && off1 < i1
                    && i1 <= lim1 - XDL_SNAKE_CNT
                    && off2 < i2
                    && i2 <= lim2 - XDL_SNAKE_CNT
                {
                    let mut k = 0;
                    while h1(i1 + k) == h2(i2 + k) {
                        if k == XDL_SNAKE_CNT - 1 {
                            best = v;
                            found = (i1, i2);
                            break;
                        }
                        k += 1;
                    }
                }
                d -= 2;
            }
            if best > 0 {
                return Split { i1: found.0, i2: found.1, min_lo: false, min_hi: true };
            }
        }

        if ec >= mxcost {
            let (mut fbest, mut fbest1) = (-1isize, -1isize);
            d = fmax;
            while d >= fmin {
                let mut i1 = kv.f(d).min(lim1);
                let mut i2 = i1 - d;
                if lim2 < i2 {
                    i1 = lim2 + d;
                    i2 = lim2;
                }
                if fbest < i1 + i2 {
                    fbest = i1 + i2;
                    fbest1 = i1;
                }
                d -= 2;
            }
            let (mut bbest, mut bbest1) = (LINE_MAX, LINE_MAX);
            d = bmax;
            while d >= bmin {
                let mut i1 = off1.max(kv.b(d));
                let mut i2 = i1 - d;
                if i2 < off2 {
                    i1 = off2 + d;
                    i2 = off2;
                }
                if i1 + i2 < bbest {
                    bbest = i1 + i2;
                    bbest1 = i1;
                }
                d -= 2;
            }
            return if (lim1 + lim2) - bbest < fbest - (off1 + off2) {
                Split { i1: fbest1, i2: fbest - fbest1, min_lo: true, min_hi: false }
            } else {
                Split { i1: bbest1, i2: bbest - bbest1, min_lo: false, min_hi: true }
            };
        }
        ec += 1;
    }
}
