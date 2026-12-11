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
//! A fitted model experts in memory, and a store that finds a tensor in
//! what a wave read or in the cache.

use super::{Fitted, IoError, Prefetch, Recent, SpanBuf, Spans};
use crate::model::{ranges, Config, ModelRefs, Store, TensorRef};
use alloc::vec;
use alloc::vec::Vec;

/// A kept expert (layer, expert) and the file spans that hold it.
type ExpertSpans = ((usize, usize), Vec<(u64, u64)>);

pub struct ExpertCache {
    /// (layer, expert), ascending, beside the buffers holding its rows.
    kept: Vec<((usize, usize), Vec<SpanBuf>)>,
}

impl ExpertCache {
    /// Each kept expert (layer, expert) and the file spans holding it.
    fn spans(fitted: &Fitted, cfg: &Config, refs: &ModelRefs) -> Vec<ExpertSpans> {
        let Some(m) = cfg.experts else { return Vec::new() };
        let mut out = Vec::new();
        for (l, experts) in fitted.keep.iter().enumerate() {
            let Some(layer) = refs.layers.get(l) else { continue };
            for e in experts {
                let Some(tensors) = m.of(&layer.ffn, *e, cfg.n_embd) else { continue };
                out.push(((l, *e), ranges(&tensors)));
            }
        }
        out
    }

    /// The bytes `load` would hold, known before any is read.
    pub fn size(fitted: &Fitted, cfg: &Config, refs: &ModelRefs) -> u64 {
        let spans = ExpertCache::spans(fitted, cfg, refs);
        spans.iter().flat_map(|k| k.1.iter()).map(|(start, end)| end - start).sum()
    }

    /// Reads every expert `fitted` keeps.
    pub fn load(
        fitted: &Fitted,
        cfg: &Config,
        refs: &ModelRefs,
        io: &mut dyn Prefetch,
    ) -> Result<ExpertCache, IoError> {
        let mut kept = Vec::new();
        for (at, spans) in ExpertCache::spans(fitted, cfg, refs) {
            let mut bufs = Vec::new();
            for (start, end) in spans {
                let mut bytes = vec![0u8; (end - start) as usize];
                io.read_at(start, &mut bytes)?;
                bufs.push(SpanBuf { base: start, len: bytes.len(), bytes, start: 0 });
            }
            kept.push((at, bufs));
        }
        Ok(ExpertCache { kept })
    }

    pub fn has(&self, layer: usize, expert: usize) -> bool {
        self.kept.binary_search_by(|k| k.0.cmp(&(layer, expert))).is_ok()
    }

    pub fn bytes(&self) -> u64 {
        self.kept.iter().flat_map(|k| k.1.iter()).map(|b| b.len as u64).sum()
    }

    fn find(&self, t: &TensorRef) -> Option<&SpanBuf> {
        self.kept.iter().flat_map(|k| k.1.iter()).find(|b| b.holds(t))
    }
}

/// The reads of a wave, then the experts of the fitted model, then the recent ones.
pub struct ReadOrKept<'a> {
    pub read: &'a Spans,
    pub kept: Option<&'a ExpertCache>,
    pub recent: Option<&'a Recent>,
}

impl Store for ReadOrKept<'_> {
    /// A tensor in neither comes back empty, as `Spans` returns it.
    fn bytes(&self, t: &TensorRef) -> &[u8] {
        if let Some(b) = self.read.0.iter().find(|b| b.holds(t)) {
            return b.bytes(t);
        }
        if let Some(b) = self.kept.and_then(|c| c.find(t)) {
            return b.bytes(t);
        }
        self.recent.and_then(|c| c.find(t)).map_or(&[], |b| b.bytes(t))
    }
}
