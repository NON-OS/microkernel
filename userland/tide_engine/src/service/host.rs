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
//! What the service needs from the program hosting it.

use crate::engine::{Engine, Runner, Vault};
use alloc::vec::Vec;
use tide_abi::{ModelInfo, OpenModel};

pub trait Host {
    /// Opens the model `req` names by digest, checked against the signed
    /// catalogue, under `handle`, and an engine for it.
    fn open_model(&mut self, handle: u32, req: &OpenModel) -> Result<(ModelInfo, Engine), i32>;

    /// The runner of the model is no longer needed.
    fn close_model(&mut self, handle: u32);

    /// The runners of a model and, when `draft` is not 0, of its draft.
    fn runners(
        &mut self,
        model: u32,
        draft: u32,
    ) -> (Option<&mut dyn Runner>, Option<&mut dyn Runner>);

    /// Whether two open models share a vocabulary, id for id.
    fn same_vocab(&self, a: u32, b: u32) -> bool;

    fn vault(&mut self) -> &mut dyn Vault;

    /// Milliseconds on the monotonic clock of the host.
    fn now_ms(&self) -> u64;

    /// The name of the model as the catalogue gives it, and the MiB its weights
    /// hold in memory.
    fn describe(&self, handle: u32) -> (&str, u32);

    /// Appends a record to the event log.
    fn log(&mut self, kind: u16, source: u16, body: &[u8]);

    /// Whether the process `pid` is still running. A session owner that
    /// is not has its sessions closed before another opens, so none is
    /// left for a later process the kernel gives the same pid.
    fn alive(&self, pid: u32) -> bool;

    /// The tokens of `text` for the open model `model`, and those that end a
    /// turn of it; `chat` takes the text as one user turn of its chat
    /// template, up to the turn of the assistant. A host that reads no
    /// vocabulary answers ENOSYS.
    fn tokenize(&self, _model: u32, _text: &str, _chat: bool) -> Result<(Vec<u32>, Vec<u32>), i32> {
        Err(tide_abi::errno::ENOSYS)
    }

    /// The bytes of `ids` for the open model `model`, special tokens left out.
    fn detokenize(&self, _model: u32, _ids: &[u32]) -> Result<Vec<u8>, i32> {
        Err(tide_abi::errno::ENOSYS)
    }
}
