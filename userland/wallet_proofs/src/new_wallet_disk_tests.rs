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
//! The power cut at every write of a new wallet and of its confirmation:
//! the next boot finds no wallet, or one it knows to be unfinished, and one
//! whose address was drawn is never called unfinished.

use crate::keep_plan::{keep_records, Came, Kept, Records};
use crate::wallet::vault::kind::{byte, read, Record};
use crate::wallet::vault::Unsealed;

/// A disk that loses power after `left` writes. It held another wallet.
struct Disk {
    left: usize,
    kind: u8,
    vault: Option<&'static str>,
}

impl Disk {
    fn write(&mut self, then: impl FnOnce(&mut Disk)) -> Result<(), Unsealed> {
        if self.left == 0 {
            return Err(Unsealed::Store);
        }
        self.left -= 1;
        then(self);
        Ok(())
    }

    /// What a boot offers: a wallet, and whether it is unfinished.
    fn boot(&self) -> Option<(&'static str, bool)> {
        self.vault.map(|v| (v, read(self.kind) == Record::Says(Came::Unfinished)))
    }
}

impl Records for Disk {
    fn clear_vault(&mut self) -> Result<(), Unsealed> {
        self.write(|d| d.vault = None)
    }
    fn kind(&mut self, came: Came) -> Result<(), Unsealed> {
        self.write(|d| d.kind = byte(came))
    }
    fn words(&mut self) -> Result<(), Unsealed> {
        self.write(|_| ())
    }
    fn clear_words(&mut self) -> Result<(), Unsealed> {
        self.write(|_| ())
    }
    fn accounts(&mut self) -> Result<(), Unsealed> {
        self.write(|_| ())
    }
    fn vault(&mut self) -> Result<(), Unsealed> {
        self.write(|d| d.vault = Some("new"))
    }
}

#[test]
fn power_lost_at_any_write_never_leaves_a_usable_unconfirmed_wallet() {
    for left in 0..=5 {
        let mut disk = Disk { left, kind: byte(Came::Words), vault: Some("old") };
        let kept = keep_records(&mut disk, Came::Unfinished);
        let found = match left {
            0 => Some(("old", false)),
            5 => Some(("new", true)),
            _ => None,
        };
        assert_eq!(disk.boot(), found, "{left} writes landed");
        assert_eq!(kept == Kept::Landed, left == 5);
    }
}

#[test]
fn power_lost_while_a_backup_is_restored_leaves_no_wallet_or_the_whole_one() {
    for left in 0..=5 {
        let mut disk = Disk { left, kind: 0, vault: None };
        let kept = keep_records(&mut disk, Came::Words);
        assert_eq!(disk.boot(), (left == 5).then_some(("new", false)), "{left} writes landed");
        assert_eq!(kept == Kept::Landed, left == 5);
    }
}

#[test]
fn a_confirmed_wallet_is_noted_before_its_address_is_drawn() {
    for left in [5, 6] {
        let mut disk = Disk { left, kind: 0, vault: None };
        assert_eq!(keep_records(&mut disk, Came::Unfinished), Kept::Landed);
        let drawn = disk.kind(Came::Words).is_ok();
        assert_eq!(disk.boot(), Some(("new", !drawn)));
    }
}

#[test]
fn only_a_record_that_says_unfinished_is_taken_for_one() {
    for b in 0..=255u8 {
        assert_eq!(read(b) == Record::Says(Came::Unfinished), b == 2);
        assert_eq!(read(b) == Record::Unclear, b > 2);
    }
    for came in [Came::Words, Came::Key, Came::Unfinished] {
        assert_eq!(read(byte(came)), Record::Says(came));
    }
}
