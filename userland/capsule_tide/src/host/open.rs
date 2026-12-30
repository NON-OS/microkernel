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
//! Opening a model the signed set names by digest: its files found on the
//! data volume at their lengths, their headers joined, then the weights
//! held in memory when they fit what is left of the heap, or streamed.

use super::keep::keep;
use super::runner::{runner, Model};
use super::Opened;
use crate::volume::{self, Volume};
use alloc::vec::Vec;
use nonos_hash::Sha256;
use tide_abi::{errno, ModelInfo, OpenModel};
use tide_engine::catalogue;
use tide_engine::engine::{Engine, ModelId};
use tide_engine::gguf::Gguf;
use tide_engine::kernels;
use tide_engine::model::{Config, ModelRefs};
use tide_engine::tide::Parts;
use tide_engine::tiers::Class;

fn vocab_digest(g: &Gguf) -> [u8; 32] {
    let mut h = Sha256::new();
    if let Ok(tokens) = g.strings(b"tokenizer.ggml.tokens") {
        for t in tokens {
            h.update(&(t.len() as u64).to_le_bytes());
            h.update(t);
        }
    }
    h.finalize()
}

/// The model, its info and its engine; `room` is the bytes still free for
/// models held in memory, and the class of the machine, if any, says how a model
/// it names is kept.
pub fn open(
    handle: u32,
    req: &OpenModel,
    room: u64,
    class: Option<&Class>,
) -> Result<(Opened, ModelInfo, Engine), i32> {
    // This host keeps no adapters. A fitted model is served for a mixture
    // streamed from the drive (`fit`); otherwise the full model.
    let mut fitted = [0u8; 32];
    if req.adapter_sha256 != [0; 32] {
        return Err(errno::EINVAL);
    }
    let files = catalogue::files(&req.model_sha256).ok_or(errno::EACCES)?;
    let keep = keep(class, &files[0], room);
    let names: Vec<Vec<u8>> = files.iter().map(|f| volume::name(f.file)).collect();
    let pinned = files
        .iter()
        .map(|f| f.digest().map(|d| (f.bytes, d)).ok_or(errno::EINVAL))
        .collect::<Result<Vec<(u64, [u8; 32])>, i32>>()?;
    // Off the signed models drive (each chunk checked against its tree) or
    // read directly (checked here against the digests), no file is copied
    // onto the volume; read through the volume, each is imported first.
    let drive = crate::drive::open_said(&pinned);
    let direct = if drive.is_none() { crate::direct::open_said(&pinned) } else { None };
    let granted = drive.is_some() || direct.is_some();
    if !granted {
        for (n, &(bytes, sha256)) in names.iter().zip(&pinned) {
            volume::verified(n, &sha256, bytes)?;
        }
    }
    let lens: Vec<u64> = pinned.iter().map(|&(b, _)| b).collect();
    let imported = alloc::vec![!granted; lens.len()];
    let mut parts = Parts::new(Volume { names, pinned, imported, direct, drive }, &lens);
    let heads =
        (0..lens.len()).map(|k| parts.head(k).map(|g| (g, lens[k]))).collect::<Result<Vec<_>, _>>();
    let g = Gguf::join(heads.map_err(|_| errno::EIO)?).map_err(|_| errno::EIO)?;
    let cfg = Config::read(&g).map_err(|_| errno::EINVAL)?;
    let refs = ModelRefs::read(&g, &cfg).map_err(|_| errno::EINVAL)?;
    let kernels = kernels::best();
    let span = parts.len();
    let (vocab, tier) = (vocab_digest(&g), files[0].tier);
    let experts = cfg.experts.map_or((0, 0), |x| (x.count as u32, x.used as u32));
    let mut info = ModelInfo {
        handle,
        n_layers: cfg.n_layer as u32,
        n_vocab: cfg.n_vocab as u32,
        n_ctx_max: cfg.n_ctx as u32,
        n_experts: experts.0,
        n_experts_used: experts.1,
        layer_bytes_max: 0,
        resident_bytes: span,
        streamed: false,
        cpu_class: kernels.class,
    };
    let (runner, held, mib) =
        runner(&keep, parts, kernels, Model { cfg, refs }, req, room, &mut info)?;
    // A streamed mixture holding experts in memory serves the fitted model.
    if held > 0 && info.streamed {
        fitted = req.fitted_sha256;
    }
    let id = ModelId { sha256: req.model_sha256, cpu_class: kernels.class, engine_version: 1 };
    let mut engine = Engine::new(cfg, id);
    engine.set_fitted(fitted);
    // The working memory of a wave is held now, so a model that opens can
    // also run a wave; with no room for it the open is refused, the sizes
    // on the kernel log.
    if let Err(r) = engine.hold_wave() {
        crate::stats::say(format_args!(
            "[TIDE] open: no room for a wave: {} bytes for {} rows, {} of logits\n",
            r.bytes, r.rows, r.logits
        ));
        return Err(errno::ENOMEM);
    }
    #[cfg(feature = "gate")]
    let words = agent_tokens::Vocab::read(&g).ok();
    let opened = Opened {
        handle,
        tier,
        held,
        mib,
        vocab,
        #[cfg(feature = "gate")]
        words,
        runner,
    };
    Ok((opened, info, engine))
}
