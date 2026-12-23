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
//! A new wallet on its way: the keyring is asked slice by slice, always
//! under the one ticket, until this window holds its words and address. An
//! answer that never came is asked for again and gets the same wallet, so
//! no silence makes a second one or leaves one nobody saw. Pure but for the
//! `Maker` it is handed, so the wallet proofs run it with lost answers.

/// The keyring as a creation needs it. Errors are its errnos, -11 none came.
pub trait Maker {
    /// The wallet of `ticket`: its id, its words left with the maker.
    fn ask(&mut self, ticket: u64) -> Result<u32, i32>;
    fn address(&mut self, id: u32) -> Result<[u8; 20], i32>;
    /// Take a wallet that cannot be named back out. True when it is gone.
    fn forget(&mut self, id: u32) -> bool;
}

/// The keyring is still looking: ask again.
const LOOKING: i32 = -115;
const SILENT: i32 = -11;
/// Silences in a row before the person is told and asked.
const PATIENCE: u8 = 3;

pub const QUIET: &str = "The keyring is not answering. Nothing was lost and no second wallet is \
     made: press Create a wallet and it goes on with the same one.";
pub const STOPPED: &str = "Stopped. Create a wallet goes on with the same one.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// Ask again on the next tick.
    Again,
    /// The wallet, its words with the maker.
    Made { id: u32, address: [u8; 20] },
    /// The keyring stopped answering; the ticket stays good.
    Quiet,
    /// The keyring said no with this errno.
    Refused(i32),
    /// Made, but its address could not be read: taken back out, or not.
    Unnamed(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Making {
    /// The id of this request; no two of this window share one.
    pub ticket: u64,
    /// Asked on each tick; false while the person is asked to go on.
    pub running: bool,
    /// When it began or went on, uptime ms, and the whole seconds since.
    pub since: i64,
    pub seconds: u32,
    silent: u8,
}

impl Making {
    pub fn new(ticket: u64, now: i64) -> Making {
        Making { ticket, running: true, since: now, seconds: 0, silent: 0 }
    }

    /// Go on with the same request.
    pub fn resume(&mut self, now: i64) {
        (self.running, self.since, self.seconds, self.silent) = (true, now, 0, 0);
    }

    /// Ask once.
    pub fn step(&mut self, maker: &mut impl Maker) -> Next {
        let asked = maker.ask(self.ticket);
        let (id, named) = match asked {
            Ok(id) => (id, maker.address(id)),
            Err(LOOKING) => {
                self.silent = 0;
                return Next::Again;
            }
            Err(SILENT) => return self.silence(),
            Err(code) => return Next::Refused(code),
        };
        match named {
            Ok(address) => Next::Made { id, address },
            Err(SILENT) => self.silence(),
            Err(_) => Next::Unnamed(maker.forget(id)),
        }
    }

    fn silence(&mut self) -> Next {
        self.silent += 1;
        if self.silent < PATIENCE {
            return Next::Again;
        }
        self.running = false;
        Next::Quiet
    }
}
