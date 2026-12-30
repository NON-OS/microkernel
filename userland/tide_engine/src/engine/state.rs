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
//! The state of the engine: one model, its sessions and their caches, the
//! receipts of finished requests, and the counters status reports.

use super::events::WaveDone;
use super::memo::Memo;
use super::prefix::Prefix;
use super::Session;
use crate::adapt::Lessons;
use crate::kv::KvCache;
use crate::model::Config;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use tide_abi::{errno, CpuClass, EndState, KvBits, Mode, Receipt};

/// What names the model in every receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelId {
    pub sha256: [u8; 32],
    pub cpu_class: CpuClass,
    pub engine_version: u32,
}

/// The rows a wave carries unless the host sets another cap. A wave holds
/// scratch for each of its rows in every layer it runs (the activations of
/// the feed-forward among them), so this bounds the scratch of a wave
/// whatever a request asks: a longer prompt is written over several waves.
pub const WAVE_ROWS: usize = 256;

/// The rows of a wave that give logits, at most: a row of logits is as
/// wide as the vocabulary, so this bounds what the head of a wave holds
/// however many sessions ride or drafts are checked. Riders past it, and
/// draft tokens past it, wait for the next wave.
pub const WAVE_LOGITS: usize = 64;

/// The working memory of a wave a model needs held for it, and the wave it
/// is for: the sizes an open names when the heap has no room for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaveRoom {
    pub bytes: u64,
    pub rows: usize,
    pub logits: usize,
}

pub struct Engine {
    pub cfg: Config,
    pub(super) sessions: Vec<Session>,
    pub(super) kvs: Vec<KvCache>,
    pub(super) free_slots: Vec<usize>,
    pub(super) next_session: u64,
    pub(super) next_request: u64,
    pub(super) waves: u64,
    pub(super) tokens: u64,
    /// The receipt fields every request on this engine shares.
    pub(super) base: Receipt,
    pub(super) receipts: VecDeque<(u64, Receipt)>,
    /// The draft model shape and its caches, slot for slot with `kvs`.
    pub(super) draft: Option<(Config, Vec<KvCache>)>,
    pub(super) accepted: u64,
    pub(super) prefixes: Vec<Prefix>,
    /// The working memory of a wave held from the open of the model on
    /// (`hold_wave`), given back to the heap while a wave runs and taken
    /// again after it, so caches never take the room a wave needs.
    pub(super) held: Vec<u8>,
    /// The most rows one wave carries; a longer prompt is written over
    /// several waves, so no layer of a wave runs long.
    pub(super) rows_per_wave: usize,
    /// The last wave run, until the host takes it (`take_wave`).
    pub(super) last_wave: Option<WaveDone>,
    /// Deterministic requests' answers, by their receipt inputs (`memo`).
    pub(super) memo: Memo,
    /// The finished answers of the target, kept while a draft is paired.
    pub(super) lessons: Lessons,
}

impl Engine {
    pub fn new(cfg: Config, model: ModelId) -> Engine {
        let base = Receipt {
            mode: Mode::Fast,
            cpu_class: model.cpu_class,
            engine_version: model.engine_version,
            model_sha256: model.sha256,
            fitted_sha256: [0; 32],
            adapter_sha256: [0; 32],
            draft_sha256: [0; 32],
            prefix: [0; 32],
            input_sha256: [0; 32],
            output_sha256: [0; 32],
            seed: 0,
            temperature_16: 0,
            top_k: 0,
            top_p_16: 1 << 16,
            kv_bits: KvBits::F16,
            n_input: 0,
            n_output: 0,
            start_position: 0,
            end_state: EndState::Length,
            draft_k: 0,
        };
        let receipts = VecDeque::new();
        Engine {
            cfg,
            sessions: Vec::new(),
            kvs: Vec::new(),
            free_slots: Vec::new(),
            next_session: 1,
            next_request: 1,
            waves: 0,
            tokens: 0,
            base,
            receipts,
            draft: None,
            accepted: 0,
            prefixes: Vec::new(),
            rows_per_wave: WAVE_ROWS,
            held: Vec::new(),
            last_wave: None,
            memo: Memo::default(),
            lessons: Lessons::default(),
        }
    }

    /// Caps the rows a wave carries (at least one); WAVE_ROWS by default.
    pub fn set_rows_per_wave(&mut self, rows: usize) {
        self.rows_per_wave = rows.max(1);
    }

    /// The most rows a wave of either lane carries.
    pub fn rows_per_wave(&self) -> usize {
        self.rows_per_wave
    }

    /// What a wave of this engine works in: `wave_bytes` of the model for
    /// its rows and WAVE_LOGITS logits.
    pub fn wave_room(&self) -> WaveRoom {
        let (rows, logits) = (self.rows_per_wave, WAVE_LOGITS.min(self.rows_per_wave));
        WaveRoom { bytes: super::wave_bytes(&self.cfg, rows, logits), rows, logits }
    }

    /// Holds the working memory of a wave, asked of the heap with a call
    /// that can fail: the host calls it when it opens the model, after
    /// any `set_rows_per_wave`, and refuses the open with the sizes it
    /// gives back when the heap has no room, so a model that opens can
    /// also run a wave.
    pub fn hold_wave(&mut self) -> Result<(), WaveRoom> {
        let want = self.wave_room();
        self.held = Vec::new();
        let bytes = usize::try_from(want.bytes).map_err(|_| want)?;
        self.held.try_reserve_exact(bytes).map_err(|_| want)
    }

    /// The bytes held for a wave now.
    pub fn wave_held(&self) -> usize {
        self.held.capacity()
    }

    /// The last wave run since the host last asked, for its event log.
    pub fn take_wave(&mut self) -> Option<WaveDone> {
        self.last_wave.take()
    }

    pub(super) fn session_mut(&mut self, id: u64) -> Result<&mut Session, i32> {
        self.sessions.iter_mut().find(|s| s.id == id).ok_or(errno::ENOENT)
    }
}
