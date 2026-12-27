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

//! What the shell knows of the verifier the keyring holds, and the blob it
//! keeps on disk for it. The shell is the one writer of that file: each
//! blob the keyring hands back is written once, and a blob read from disk
//! is already kept.

use alloc::vec::Vec;

use super::disk::Disk;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Known {
    /// Not asked yet, or the keyring has not answered.
    #[default]
    Unknown,
    /// No passphrase is set: locking is not offered.
    Absent,
    Set,
}

#[derive(Default)]
pub struct Verifier {
    known: Known,
    blob: Vec<u8>,
    kept: bool,
    /// This boot asked the person to choose one already.
    asked: bool,
    /// What the disk said of the record (disk.rs).
    disk: Disk,
}

impl Verifier {
    pub fn known(&self) -> Known {
        self.known
    }

    /// The keyring's standing: whether it holds a record, and its blob.
    pub fn standing(&mut self, set: bool, blob: &[u8]) {
        self.known = if set { Known::Set } else { Known::Absent };
        if set {
            self.took(blob);
        }
    }

    /// A blob the keyring handed back for the record it holds now.
    pub fn took(&mut self, blob: &[u8]) {
        self.known = Known::Set;
        if blob != self.blob.as_slice() {
            self.blob = blob.to_vec();
            self.kept = false;
        }
    }

    /// What the disk says of the record, read again until it is settled.
    pub fn disk(&self) -> Disk {
        self.disk
    }

    pub fn set_disk(&mut self, disk: Disk) {
        self.disk = disk;
    }

    /// Whether the lock waits: the keyring is not known to hold a record,
    /// and the disk has not settled that there is none. A record read and
    /// not yet taken by the keyring waits too.
    pub fn waiting(&self) -> bool {
        self.known != Known::Set && self.disk != Disk::Absent
    }

    /// Whether the disk is to be asked for the record.
    pub fn ask_disk(&self) -> bool {
        self.disk == Disk::NotYet || self.waiting()
    }

    /// The blob read back from disk, which the keyring took.
    pub fn loaded(&mut self, blob: &[u8]) {
        self.disk = Disk::Record;
        self.known = Known::Set;
        self.blob = blob.to_vec();
        self.kept = true;
    }

    /// The blob the shell holds, to hand a keyring that lost its record.
    pub fn blob(&self) -> &[u8] {
        &self.blob
    }

    /// The blob to write, when one is not on disk yet. An empty blob (the
    /// record could not be sealed) is never written, and nothing is written
    /// while the disk has not said whether a record is there: a record that
    /// exists is replaced only by the keyring's next blob for it.
    pub fn due_write(&self) -> Option<&[u8]> {
        let known = self.disk != Disk::NotYet;
        (known && !self.kept && !self.blob.is_empty()).then_some(self.blob.as_slice())
    }

    pub fn written(&mut self) {
        self.kept = true;
    }

    /// Whether to ask the person to choose a passphrase now: the keyring
    /// holds none, the disk settled with no record, and this boot has not
    /// asked.
    pub fn ask_due(&self) -> bool {
        self.known == Known::Absent && self.disk == Disk::Absent && !self.asked
    }

    pub fn asked(&mut self) {
        self.asked = true;
    }
}
