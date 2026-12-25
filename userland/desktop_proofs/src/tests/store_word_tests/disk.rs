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

//! What the shell says of the boot disk, from the four bytes the kernel
//! serves (src/hardware/block_device/disk_record.rs): it waits in silence
//! while the disk is on its way, says once why saving is off, in a line a
//! toast holds whole, and takes back a boot with no disk to keep once the
//! kernel finds one after all.

use crate::store_state::disk_word::{disk_word, DiskWord, KEPT_LINE, NO_DISK_LINE, WAITING_LINE};
use crate::toast_state::toast::TOAST_TEXT_MAX;

const KERNEL: &str = include_str!("../../../../../src/hardware/block_device/disk_record.rs");
const SHELL: &str = include_str!("../../../../capsule_desktop_shell/src/server/disk_health.rs");

#[test]
fn the_records_the_kernel_serves_read_as_it_means_them() {
    assert!(KERNEL.contains("[VERSION, state, why, 0]"));
    let codes = [
        "const VERSION: u8 = 1;",
        "const WAITING: u8 = 0;",
        "const KEPT: u8 = 1;",
        "const OFF: u8 = 2;",
        "const NO_BOOT: u8 = 3;",
        "DiskOff::Differs => 1,",
        "DiskOff::DriverEnded => 2,",
        "DiskOff::NoPlaces => 3,",
        "DiskOff::Departed => 4,",
    ];
    for c in codes {
        assert!(KERNEL.contains(c), "{c}");
    }
    assert_eq!(disk_word(&[1, 0, 0, 0]), Some(DiskWord::Waiting));
    assert_eq!(disk_word(&[1, 1, 0, 0]), Some(DiskWord::Settled), "kept");
    assert_eq!(disk_word(&[1, 3, 0, 0]), Some(DiskWord::NoDisk), "no NONOS disk, for now");
    for why in 1..=4 {
        let Some(DiskWord::Off(line)) = disk_word(&[1, 2, why, 0]) else { panic!("why {why}") };
        assert!(line.starts_with(b"Saving off"), "why {why}");
        assert!(line.len() <= TOAST_TEXT_MAX, "why {why} cut in a toast");
    }
    for line in [WAITING_LINE, NO_DISK_LINE, KEPT_LINE] {
        assert!(line.len() <= TOAST_TEXT_MAX, "{line:?} cut in a toast");
    }
    assert!(NO_DISK_LINE.starts_with(b"Saving off") && KEPT_LINE.starts_with(b"Saving on"));
}

#[test]
fn a_record_it_cannot_read_is_never_taken_for_saving_on() {
    for bad in [&[2u8, 1, 0, 0][..], &[1, 2, 0, 0], &[1, 2, 9, 0], &[1, 4, 0, 0], &[1, 1, 0], &[]] {
        assert_eq!(disk_word(bad), None, "{bad:?}");
    }
}

#[test]
fn the_wait_is_a_notice_after_a_delay_and_saving_off_is_held() {
    let flat: String = SHELL.split_whitespace().collect();
    let at = |s: &str| {
        let s: String = s.split_whitespace().collect();
        flat.find(&s).unwrap_or_else(|| panic!("no {s}"))
    };
    assert!(SHELL.contains("const SHOWN_AFTER_MS: i64 = 20_000;"));
    assert!(at("SHOWN_AFTER_MS &&") < at("ctx.toasts.push(WAITING_LINE, NotifyLevel::Info, now);"));
    assert_eq!(SHELL.matches("toasts.push").count(), 1, "another toast");
    assert_eq!(SHELL.matches("toasts.replace(").count(), 2, "another toast");
    assert_eq!(SHELL.matches("replace_held(").count(), 2, "saving off as a passing notice");
}

#[test]
fn no_disk_to_keep_is_said_but_never_held_for_the_boot() {
    let flat: String = SHELL.split_whitespace().collect();
    let arm = |from: &str, to: &str| {
        let (from, to): (String, String) =
            (from.split_whitespace().collect(), to.split_whitespace().collect());
        let at = flat.find(&from).unwrap_or_else(|| panic!("no {from}"));
        let end = flat[at..].find(&to).unwrap_or_else(|| panic!("no {to}"));
        flat[at..at + end].to_string()
    };
    let no_disk = arm("Some(DiskWord::NoDisk) =>", "Some(DiskWord::Settled) =>");
    assert!(no_disk.contains("replace_held(NO_DISK_LINE,NotifyLevel::Warn,now,"));
    assert!(no_disk.contains("if!TOLD_NO_DISK.swap(true,Ordering::Relaxed)"), "said each poll");
    assert!(!no_disk.contains("DONE"), "no disk to keep held while the kernel may leave it");
    let taken = "|t|t==NO_DISK_LINE);";
    let kept = arm("Some(DiskWord::Settled) =>", "None =>");
    assert!(kept.contains("DONE.store(true"), "{kept}");
    assert!(kept.contains(&format!("ctx.toasts.replace(KEPT_LINE,NotifyLevel::Info,now,{taken}")));
    let waiting = arm("Some(DiskWord::Waiting) =>", "let since");
    let back = format!("ctx.toasts.replace(WAITING_LINE,NotifyLevel::Info,now,{taken}");
    assert!(waiting.contains(&back), "a disk looked for again still shown missing");
}
