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
//! How the weights of an opened model are kept: held in memory when the class
//! and the heap allow, in the room of the weights when it has a run for
//! them (weights.rs), or riding the tide from the volume, a fitted
//! mixture keeping the experts the work of the machine chooses.

use super::keep::Keep;
use crate::fitted::Asked;
use crate::volume::Volume;
use crate::workers::Hands;
use alloc::boxed::Box;
use tide_abi::{errno, ModelInfo, OpenModel, ALLOW_FITTED};
use tide_engine::engine::{Held, Riding, Runner};
use tide_engine::kernels::Kernels;
use tide_engine::model::{Config, ModelRefs};
use tide_engine::tide::{Parts, Plan};

fn asked<'a>(req: &'a OpenModel, cfg: &Config) -> Asked<'a> {
    Asked {
        model: &req.model_sha256,
        fitted: &req.fitted_sha256,
        allowed: req.flags & ALLOW_FITTED != 0,
        layers: cfg.n_layer,
        experts: cfg.experts.map_or(0, |x| x.count),
    }
}

/// A model shape and where its tensors lie, read from its header.
pub(super) struct Model {
    pub(super) cfg: Config,
    pub(super) refs: ModelRefs,
}

/// The runner of the model, the bytes it holds in memory, and the MiB its
/// weights take; a streamed model `info` says so. `room` is the bytes
/// still free for models held in memory.
pub(super) fn runner(
    keep: &Keep,
    mut parts: Parts<Volume>,
    kernels: &'static Kernels,
    Model { cfg, refs }: Model,
    req: &OpenModel,
    room: u64,
    info: &mut ModelInfo,
) -> Result<(Box<dyn Runner>, u64, u32), i32> {
    let span = parts.len();
    if keep.holds(span) {
        let mut file = super::weights::room_for(span)?;
        let room = &super::weights::ROOM;
        if !file.in_room() && room.bytes() > 0 {
            crate::stats::say(format_args!(
                "[TIDE] open: the room of the weights has no run of {} MiB, {} MiB the largest free; held in the heap\n",
                span >> 20,
                room.largest() >> 20
            ));
        }
        parts.read_into(0, &mut file).map_err(|_| errno::EIO)?;
        Ok((
            Box::new(Held { pool: Hands, kernels, file, cfg, refs, head: None }),
            span,
            (span >> 20) as u32,
        ))
    } else {
        let plan = Plan::new(&refs, &mut parts).map_err(|_| errno::EIO)?;
        // The window of the class for it holds two of its largest units, or the
        // model is refused rather than paged.
        if !keep.window_fits(plan.max_unit) {
            return Err(errno::ENOMEM);
        }
        info.layer_bytes_max = plan.max_unit;
        (info.resident_bytes, info.streamed) = (0, true);
        let mib = (plan.max_unit >> 20) as u32;
        let experts = super::fit::kept(&asked(req, &cfg), &cfg, &refs, &mut parts, room);
        let kept = experts.as_ref().map_or(0, |c| c.bytes());
        // Read ahead on a thread of its own, or in place where none starts.
        let runner: Box<dyn Runner> = match crate::reading::reading(parts) {
            Ok(io) => Box::new(Riding::new((Hands, kernels), (cfg, refs, plan), io, experts)),
            Err(io) => Box::new(Riding::new((Hands, kernels), (cfg, refs, plan), *io, experts)),
        };
        Ok((runner, kept, mib))
    }
}
