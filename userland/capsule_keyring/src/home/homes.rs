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

//! The kept homes' master key, sealed and open (mod.rs).

use alloc::vec::Vec;

use super::seal::{kek, open_master, seal_master, HomeError, MASTER_SEALED_LEN};

/// How long the shell may go unheard before no new home is made: it asks
/// the keyring for its standing every 5 s, so three of those missed. A
/// shell that locked and could not say so (its shut timed out) tries again
/// each tick; until it is heard again, nothing new is keyed.
pub const HEARD_MS: i64 = 15_000;

/// Opens of listing keys allowed in one window of OPEN_WINDOW_MS: a run
/// opens each home once at its start, so a handful is plenty.
pub const OPENS: u32 = 8;
pub const OPEN_WINDOW_MS: i64 = 60_000;

/// The master: sealed as the blob keeps it, and open while unlocked.
#[derive(Default)]
pub struct Homes {
    sealed: Option<Vec<u8>>,
    open: Option<[u8; 32]>,
    /// The sealed master did not open under the right passphrase: it is kept
    /// as it is, never replaced, and no home key is had.
    stuck: bool,
    /// When the shell was last heard from, by its uptime.
    heard_ms: Option<i64>,
    /// The window of opens: when it began and how many it took.
    opens: (i64, u32),
    /// A master drawn this boot whose blob the shell has not yet said is
    /// on the disk: no home is keyed under it until it is.
    unwritten: bool,
}

/// What a right check did to the homes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opened {
    /// The sealed master opened.
    Open,
    /// There was none: one was drawn, and the blob is to be made again.
    Made,
    /// The sealed master does not open under this passphrase and machine.
    Stuck,
    /// No master could be had now (no machine root or no entropy).
    None,
}

impl Homes {
    /// The sealed master the blob carries, as it was read.
    pub fn taken(&mut self, sealed: Option<Vec<u8>>) {
        self.sealed = sealed;
        self.stuck = false;
        self.unwritten = false;
    }

    /// The shell wrote the blob that carries the sealed master.
    pub fn written(&mut self) {
        self.unwritten = false;
    }

    /// Whether the sealed master is in a blob on the disk.
    pub fn on_disk(&self) -> bool {
        !self.unwritten
    }

    /// The person gave up kept homes whose master does not open: it is
    /// dropped, and the next right check or change draws another.
    pub fn forget(&mut self) {
        self.shut();
        self.sealed = None;
        self.stuck = false;
        self.unwritten = false;
    }

    /// The sealed master to keep in the blob.
    pub fn sealed(&self) -> Option<&[u8]> {
        self.sealed.as_deref()
    }

    /// The open master, while unlocked.
    pub fn master(&self) -> Option<&[u8; 32]> {
        self.open.as_ref()
    }

    pub fn stuck(&self) -> bool {
        self.stuck
    }

    /// The shell asked something at `now_ms`.
    pub fn heard(&mut self, now_ms: i64) {
        self.heard_ms = Some(now_ms);
    }

    /// Whether the shell was heard from in the last HEARD_MS: a new home is
    /// keyed only then.
    pub fn heard_lately(&self, now_ms: i64) -> bool {
        self.heard_ms.is_some_and(|at| (0..=HEARD_MS).contains(&now_ms.saturating_sub(at)))
    }

    /// One more open at `now_ms`, if the window has room for it.
    pub fn take_open(&mut self, now_ms: i64) -> bool {
        let (start, n) = self.opens;
        if now_ms.saturating_sub(start) >= OPEN_WINDOW_MS || now_ms < start {
            self.opens = (now_ms, 1);
            return true;
        }
        if n >= OPENS {
            return false;
        }
        self.opens = (start, n + 1);
        true
    }

    /// A right check with `pass_key` on a machine of `root`: the sealed
    /// master opened, or a new one drawn from `fresh` (key, then nonce)
    /// when there is none.
    pub fn unlock(
        &mut self,
        root: &[u8; 32],
        pass_key: &[u8; 32],
        fresh: &mut dyn FnMut() -> Option<[u8; 44]>,
    ) -> Opened {
        let Ok(mut k) = kek(root, pass_key) else { return Opened::None };
        let out = match self.sealed.as_deref() {
            Some(sealed) => match open_master(&k, sealed) {
                Ok(mut master) => {
                    self.put(&mut master);
                    Opened::Open
                }
                Err(_) => {
                    self.stuck = true;
                    Opened::Stuck
                }
            },
            None => match draw(&k, fresh) {
                Some((mut master, sealed)) => {
                    self.sealed = Some(sealed.to_vec());
                    self.put(&mut master);
                    self.unwritten = true;
                    Opened::Made
                }
                None => Opened::None,
            },
        };
        wipe(&mut k);
        out
    }

    /// The passphrase changed to the one of `new_key`: the open master is
    /// sealed again under it, in the same blob as the new record. False
    /// when there is no open master to seal, or it could not be sealed:
    /// the caller then keeps the old record and its sealed master.
    pub fn rekey(&mut self, root: &[u8; 32], new_key: &[u8; 32], nonce: &[u8; 12]) -> bool {
        let Some(master) = self.open.as_ref() else { return self.sealed.is_none() };
        let Ok(mut k) = kek(root, new_key) else { return false };
        let sealed = seal_master(&k, master, nonce);
        wipe(&mut k);
        match sealed {
            Ok(s) => {
                self.sealed = Some(s.to_vec());
                true
            }
            Err(HomeError::Wrong | HomeError::NotMade) => false,
        }
    }

    /// The screen locked: the open master is wiped.
    pub fn shut(&mut self) {
        if let Some(m) = self.open.as_mut() {
            wipe(m);
        }
        self.open = None;
    }

    /// `master` taken in; the caller's copy is wiped.
    fn put(&mut self, master: &mut [u8; 32]) {
        self.shut();
        self.open = Some(*master);
        wipe(master);
        self.stuck = false;
    }
}

impl Drop for Homes {
    fn drop(&mut self) {
        self.shut();
    }
}

fn wipe(b: &mut [u8]) {
    nonos_lock::wipe::secure_zero(b);
}

/// A new master and its seal under `k`, from 44 fresh bytes.
fn draw(
    k: &[u8; 32],
    fresh: &mut dyn FnMut() -> Option<[u8; 44]>,
) -> Option<([u8; 32], [u8; MASTER_SEALED_LEN])> {
    let mut bytes = fresh()?;
    let (mut master, mut nonce) = ([0u8; 32], [0u8; 12]);
    master.copy_from_slice(&bytes[..32]);
    nonce.copy_from_slice(&bytes[32..]);
    wipe(&mut bytes);
    let sealed = seal_master(k, &master, &nonce).ok();
    wipe(&mut nonce);
    match sealed {
        Some(s) => Some((master, s)),
        None => {
            wipe(&mut master);
            None
        }
    }
}
