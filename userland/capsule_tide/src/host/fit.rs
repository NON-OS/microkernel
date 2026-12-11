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
//! The fitted model a streamed open keeps in memory: its experts read once,
//! the rest of the model through the tide. Served the full model instead,
//! the open says why on the kernel log.

use crate::fitted::file;
use crate::fitted::rule::{choose, wanted, Asked, Why};
use crate::stats::note;
use crate::text::fitted_name;
use tide_engine::model::{Config, ModelRefs};
use tide_engine::tide::{ExpertCache, Fitted, Prefetch};

/// The experts kept, or none, with `room` the bytes still free.
pub fn kept(
    a: &Asked,
    cfg: &Config,
    refs: &ModelRefs,
    io: &mut dyn Prefetch,
    room: u64,
) -> Option<ExpertCache> {
    let chosen = wanted(a).and_then(|()| {
        let len = Fitted::file_len(a.layers, a.experts);
        let bytes = file::read(&fitted_name(a.fitted), a.fitted, len);
        choose(a, bytes.as_deref(), |f| ExpertCache::size(f, cfg, refs), room)
    });
    let why = match chosen {
        Ok(f) => match ExpertCache::load(&f, cfg, refs, io) {
            Ok(cache) => return Some(cache),
            Err(e) => alloc::format!("a read failed, {e:?}"),
        },
        Err(Why::NotNamed) => return None,
        Err(why) => alloc::format!("{why:?}"),
    };
    note(alloc::format!("[TIDE] fitted model not served ({why}): the full model\n").as_bytes());
    None
}
