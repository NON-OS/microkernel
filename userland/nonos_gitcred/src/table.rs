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

//! The credential table and every decision about it.
//!
//! The keyring checks who is asking (stamped pid, registry name, the
//! KEYRING capability) and whether the kernel's record for the asker's
//! workbench holds the person's grant for the host, and seals; the table
//! decides what may be stored, loaded and released, given those answers
//! and the day.

use crate::entry::Entry;
use crate::field;
use crate::index::Index;

/// How many credentials the keyring holds.
pub const SLOTS: usize = 16;

/// Who is asking for a release, as the keyring established it at this call.
#[derive(Clone, Copy, Debug)]
pub struct Asker {
    /// The sender owns an `app.terminal*` name and holds KEYRING.
    pub may: bool,
    /// The sender runs in a workbench whose kernel record holds the
    /// person's grant to use a credential for the host asked about. The
    /// grant is given in the kernel's own strip, which userland can neither
    /// read nor cover, and lasts the boot; a sender in no workbench has none.
    pub granted: bool,
}

/// Why a request was refused. Behind the grant, release answers tell apart
/// what git says to the person: no entry, expired, clock. Without it, they
/// are all `NoConsent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The caller may not make this request.
    NotAllowed,
    /// A field or frame broke its rule.
    Invalid,
    /// The credential was asked for over a scheme other than https.
    Insecure,
    /// No index is held yet: the shell loads it (or starts one) first.
    NoIndex,
    /// No entry for this host and path, in this caller's workbench.
    NoEntry,
    /// The entry's expiry day has passed.
    Expired,
    /// The clock reads earlier than the entry's enrolment, or than its last
    /// release this boot: refused rather than trusting a clock set back.
    Clock,
    /// The person has not granted this workbench the host's credential this
    /// boot.
    NoConsent,
    /// Every slot is taken.
    Full,
    /// The blob is not the generation the index holds for its slot, or its
    /// slot is already filled.
    Stale,
    /// The generation counter is spent.
    Exhausted,
}

/// The credentials, the index that says which blobs are current, and each
/// entry's last release day this boot.
#[derive(Default)]
pub struct Table {
    slots: [Option<Entry>; SLOTS],
    index: Option<Index>,
    last_release: [u32; SLOTS],
}

/// What the person sees of one entry: never the token.
pub struct Listed<'a> {
    pub slot: u8,
    pub entry: &'a Entry,
}

impl Table {
    /// Take the index the shell kept (`Some`), or start one when it has none
    /// (`None`). Only once a boot: a second index would let a replaced one
    /// in.
    pub fn take_index(&mut self, index: Option<Index>) -> Result<&Index, Refusal> {
        if self.index.is_some() {
            return Err(Refusal::Stale);
        }
        Ok(self.index.insert(index.unwrap_or_default()))
    }

    pub fn index(&self) -> Option<&Index> {
        self.index.as_ref()
    }

    /// Store a new entry, replacing one for the same host and prefix if
    /// there is one. Returns its slot; the entry's generation and enrolment
    /// day are set here.
    pub fn enrol(&mut self, mut entry: Entry, today: u32) -> Result<u8, Refusal> {
        entry.check().map_err(|_| Refusal::Invalid)?;
        if entry.expiry_day != 0 && entry.expiry_day < today {
            return Err(Refusal::Invalid);
        }
        let index = self.index.as_mut().ok_or(Refusal::NoIndex)?;
        let same = |e: &Entry| e.host == entry.host && e.prefix == entry.prefix;
        let slot = self
            .slots
            .iter()
            .position(|s| s.as_ref().is_some_and(same))
            .or_else(|| self.slots.iter().position(Option::is_none))
            .ok_or(Refusal::Full)?;
        entry.generation = index.issue(slot).ok_or(Refusal::Exhausted)?;
        entry.enrolled_day = today;
        self.slots[slot] = Some(entry);
        self.last_release[slot] = 0;
        Ok(slot as u8)
    }

    /// Take back an entry the shell kept, if it is the one the index holds
    /// for its slot and the slot is empty.
    pub fn load(&mut self, slot: u8, entry: Entry) -> Result<(), Refusal> {
        let index = self.index.as_ref().ok_or(Refusal::NoIndex)?;
        let s = slot as usize;
        if s >= SLOTS || entry.check().is_err() {
            return Err(Refusal::Invalid);
        }
        if entry.generation == 0 || index.slots[s] != entry.generation || self.slots[s].is_some() {
            return Err(Refusal::Stale);
        }
        self.slots[s] = Some(entry);
        self.last_release[s] = 0;
        Ok(())
    }

    /// Remove the entry in `slot` if it is still `generation`; the token is
    /// wiped as the entry drops.
    pub fn remove(&mut self, slot: u8, generation: u32) -> Result<(), Refusal> {
        let index = self.index.as_mut().ok_or(Refusal::NoIndex)?;
        let s = slot as usize;
        match self.slots.get(s) {
            Some(Some(e)) if e.generation == generation => {}
            _ => return Err(Refusal::NoEntry),
        }
        self.slots[s] = None;
        index.slots[s] = 0;
        Ok(())
    }

    /// Every entry, for the panel: host, prefix, user, days and generation,
    /// never the token.
    pub fn list(&self) -> impl Iterator<Item = Listed<'_>> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.as_ref().map(|entry| Listed { slot: i as u8, entry }))
    }

    /// The user and token to send over `scheme` to `host` for `path`, if
    /// every rule holds, checked in this order:
    ///
    /// 1. the asker may ask;
    /// 2. the scheme is `https` and the host and path are well formed;
    /// 3. the person has granted the asker's workbench this host's
    ///    credential this boot;
    /// 4. an entry's host matches exactly and the path lies under its prefix
    ///    by whole segments (the longest such prefix wins);
    /// 5. it has not expired;
    /// 6. the clock has not gone back past its enrolment or its last release
    ///    this boot.
    ///
    /// The grant comes before the lookup, so an asker without it learns
    /// nothing of what is held: no entry, an expired one and one refused
    /// for the clock all answer `NoConsent` alike. Behind the grant the
    /// refusals are told apart, for git to say which.
    ///
    /// Expiry trusts the clock. The clock rule catches it set back within
    /// a boot or before the enrolment; across boots, a clock set back can
    /// stretch an expiry. Stated, not hidden: the forge's own expiry on the
    /// token is what bounds it.
    pub fn release(
        &mut self,
        asker: Asker,
        scheme: &[u8],
        host: &[u8],
        path: &[u8],
        today: u32,
    ) -> Result<(&[u8], &[u8]), Refusal> {
        if !asker.may {
            return Err(Refusal::NotAllowed);
        }
        // Basic auth over anything but TLS hands the token to whoever
        // answers the name; a remote or an insteadOf set to http:// would.
        if scheme != b"https" {
            return Err(Refusal::Insecure);
        }
        field::host(host).map_err(|_| Refusal::Invalid)?;
        field::path(path, field::PATH_MAX).map_err(|_| Refusal::Invalid)?;
        if !asker.granted {
            return Err(Refusal::NoConsent);
        }
        let mut best: Option<usize> = None;
        for (i, slot) in self.slots.iter().enumerate() {
            let Some(e) = slot else { continue };
            if e.host != host || !field::under(&e.prefix, path).unwrap_or(false) {
                continue;
            }
            let longer = best
                .and_then(|b| self.slots[b].as_ref())
                .is_none_or(|b| e.prefix.len() > b.prefix.len());
            if longer {
                best = Some(i);
            }
        }
        let i = best.ok_or(Refusal::NoEntry)?;
        let e = self.slots[i].as_ref().ok_or(Refusal::NoEntry)?;
        if !e.live(today) {
            return Err(Refusal::Expired);
        }
        if today < e.enrolled_day || today < self.last_release[i] {
            return Err(Refusal::Clock);
        }
        self.last_release[i] = today;
        Ok((&e.user, &e.token))
    }

    /// How many slots hold an entry.
    pub fn len(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
