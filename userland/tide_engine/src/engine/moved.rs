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
//! Agents as processes: a session not riding the waves can sleep, its cache
//! The image of a session that moves between two engines: its spec, every
//! token of its context and, if a request is running or ended, that
//! request as it stands. The cache is not in it. The tokens of a session
//! are a function of its context, its seed and the position, whatever
//! waves wrote the cache, so the engine it arrives in writes the cache
//! again from the context and goes on with the tokens the first engine
//! would have made. A session opened on a prefix says how many tokens of
//! its context are the prefix, so it opens on the same prefix where it
//! arrives and its receipt names it. The image names the model by its
//! SHA-256 and ends with the SHA-256 of all before it, so a changed image
//! is refused.

use super::{Request, Session};
use alloc::vec::Vec;
use nonos_hash::sha256;

pub(super) const MAGIC: &[u8; 12] = b"tide.move.v2";

fn word(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn long(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn tokens(out: &mut Vec<u8>, t: &[u32]) {
    word(out, t.len() as u32);
    t.iter().for_each(|v| word(out, *v));
}

/// The image of `s` on the model whose file has the digest `model`, the
/// first `held` tokens of its context those of the prefix it was opened
/// on (0 for none).
pub(super) fn image(model: &[u8; 32], s: &Session, held: u32) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(model);
    word(&mut out, s.spec.priority as u32);
    word(&mut out, s.spec.mode as u32);
    word(&mut out, s.spec.kv_bits as u32);
    word(&mut out, s.spec.draft_k);
    long(&mut out, s.spec.seed);
    word(&mut out, held);
    tokens(&mut out, &s.context);
    word(&mut out, u32::from(s.request.is_some()));
    if let Some(r) = &s.request {
        request(&mut out, r);
    }
    let sum = sha256(&out);
    out.extend_from_slice(&sum);
    out
}

fn request(out: &mut Vec<u8>, r: &Request) {
    word(out, r.max_new);
    word(out, r.sampling.temperature_16);
    word(out, r.sampling.top_k);
    word(out, r.sampling.top_p_16);
    word(out, r.state as u32);
    word(out, r.n_input);
    word(out, r.delivered as u32);
    long(out, r.start_position);
    out.extend_from_slice(&r.input_sha256);
    tokens(out, &r.stop);
    tokens(out, &r.produced);
}
