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

//! How setup waits for vfs to load the store before it reads what an
//! earlier boot kept. A store vfs says is still loading is waited for however
//! long it takes: asked before it ends, setup would read a kept record as
//! absent and ask its questions again. Only a vfs that stops answering is
//! given up on.

/// How long vfs may go without answering before setup stops waiting.
pub const SILENT_MS: u64 = 30_000;

/// What vfs said when asked whether the store has loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Store {
    Loaded,
    Loading,
    /// No answer, or one that could not be read.
    Silent,
}

impl Store {
    /// From the answer `store_settled` gives.
    pub fn of(answer: Result<bool, i32>) -> Store {
        match answer {
            Ok(true) => Store::Loaded,
            Ok(false) => Store::Loading,
            Err(_) => Store::Silent,
        }
    }
}

/// What setup does after one ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The store has loaded: what is not there is really absent.
    Read,
    Wait,
    /// vfs has said nothing for `SILENT_MS`.
    GiveUp,
}

/// The wait across asks. An answer of any kind starts the silence over.
#[derive(Clone, Copy, Debug, Default)]
pub struct StoreWait {
    silent_since: Option<u64>,
}

impl StoreWait {
    /// `now` is the uptime in milliseconds, or `None` when it could not be
    /// read; a silent vfs and no clock to bound the silence give up.
    pub fn step(&mut self, store: Store, now: Option<u64>) -> Next {
        match store {
            Store::Loaded => Next::Read,
            Store::Loading => {
                self.silent_since = None;
                Next::Wait
            }
            Store::Silent => {
                let Some(now) = now else { return Next::GiveUp };
                let since = *self.silent_since.get_or_insert(now);
                if now.saturating_sub(since) >= SILENT_MS {
                    Next::GiveUp
                } else {
                    Next::Wait
                }
            }
        }
    }
}
