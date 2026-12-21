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

//! One command after another for `up`; INIT_COMPLETE arriving meanwhile is
//! remembered, so the wait for it is skipped when it already came.

use super::super::bringup::is_legacy;
use super::super::cmds::INIT_COMPLETE_NOTIF;
use super::super::dev::Dev;
use super::super::packet::Packet;
use super::super::region::{Clock, Region};
use super::UpError;
use crate::regs::Mmio;

type Reply<'r> = &'r mut dyn FnMut(&[u8]);

pub(super) struct Seq<'d, 'a, M: Mmio, R: Region + ?Sized, C: Clock> {
    pub(super) dev: &'d mut Dev<'a, M, R>,
    pub(super) c: &'d mut C,
    pub(super) done: bool,
}

impl<M: Mmio, R: Region + ?Sized, C: Clock> Seq<'_, '_, M, R, C> {
    pub(super) fn with(
        &mut self,
        id: (u8, u8),
        payload: &[u8],
        reply: Reply<'_>,
    ) -> Result<(), UpError> {
        let done = &mut self.done;
        let mut other = |p: &Packet<'_>| {
            if is_legacy(p, INIT_COMPLETE_NOTIF) && !p.is_reply() {
                *done = true;
            }
        };
        let e = |e| UpError::Command(id.0, id.1, e);
        self.dev.command(self.c, id, payload, reply, &mut other).map_err(e)
    }

    pub(super) fn send(&mut self, id: (u8, u8), payload: &[u8]) -> Result<(), UpError> {
        self.with(id, payload, &mut |_| {})
    }
}
