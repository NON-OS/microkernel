// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Escape while the disk is written: offered and taken until the table goes
//! down, or the boot sector of an update, and neither after.

use install_screen_proofs::install::job::Phase;
use install_screen_proofs::install::state::{Choice, Screen, State};
use install_screen_proofs::install::ui::keys::keys;
use nonos_app_skeleton::KEY_ESC;
use nonos_blk_client::Contents;
use nonos_disk::{install, BlockSink, SinkError, StoreImage, Verifier, ENTROPY_BYTES};

use crate::again::press;
use crate::cases::{confirm, full_frame, update, writing};
use crate::machine::image;
use crate::said::fits;

/// A disk that takes everything and keeps nothing.
struct Takes(u64);

impl BlockSink for Takes {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(self.0)
    }
    fn write_at(&mut self, _: u64, _: &[u8]) -> Result<(), SinkError> {
        Ok(())
    }
    fn read_at(&mut self, _: u64, out: &mut [u8]) -> Result<(), SinkError> {
        out.fill(0);
        Ok(())
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        Ok(())
    }
}

/// An install and an update as they run, and why each says it was stopped.
fn running() -> [(State, &'static str); 2] {
    [
        (confirm(Contents::OtherGpt, ""), "stopped by you before the table was written"),
        (update(Choice::Update, true, ""), "stopped by you before the update was complete"),
    ]
    .map(|(s, why)| (writing(s, 40), why))
}

#[test]
fn escape_stops_a_write_before_its_table_and_says_so() {
    for (mut s, why) in running() {
        let (offered, warning) = keys(&s);
        assert!(offered.iter().any(|k| k.0 == "Esc"), "{why}");
        assert_eq!(warning, "Do not power off");
        press(&mut s, KEY_ESC);
        assert!(s.screen == Screen::Failed && s.job.is_none());
        assert_eq!(s.outcome.as_ref().and_then(|o| o.error.as_deref()), Some(why));
        let old_system = s.outcome.as_ref().map(|o| o.old_system);
        assert_eq!(old_system, Some(s.updating()), "{why}: no write was made yet");
        fits(why, &s);
    }
}

/// The write is past what may be stopped: its session has nothing left.
#[test]
fn escape_is_neither_offered_nor_taken_once_the_table_goes_down() {
    let mut sink = Takes(running()[0].0.disks[0].size / 512);
    let entropy = [7; ENTROPY_BYTES];
    let receipt =
        install(&mut sink, &image().as_disk_image(), StoreImage::empty(), entropy, &mut |_| {});
    let receipt = receipt.expect("it takes everything");
    for (mut s, why) in running() {
        let before = full_frame(&s, 1280, 720, None).px;
        s.job.as_mut().expect("it runs").phase = Phase::Verifying(Verifier::new(&receipt));
        let (offered, warning) = keys(&s);
        assert!(offered.is_empty(), "{why}: no key does anything now");
        assert_eq!(warning, "Do not power off");
        assert!(full_frame(&s, 1280, 720, None).px != before);
        press(&mut s, KEY_ESC);
        assert!(s.screen == Screen::Writing && s.job.is_some(), "{why}: Escape is not taken");
    }
}
