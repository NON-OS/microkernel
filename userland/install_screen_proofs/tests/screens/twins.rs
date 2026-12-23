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

//! Two disks of one model that give no serial are told apart by where they
//! are attached, in the list and on the confirm screen; and a controller
//! with no disk on it is not called one.

use install_screen_proofs::install::state::{Screen, State};
use install_screen_proofs::install::ui::disk::{name, place};
use nonos_blk_client::{Contents, Disk, Driver};
use nonos_brand::screen::ink::{width, Style};
use nonos_brand::screen::layout::layout;

use crate::cases::{confirm, full_frame};
use crate::machine::{disk, state};

fn twin(instance: u8) -> Disk {
    let d = disk(Driver::Nvme, "PLAIN NVME 512", "", 512_110_190_592, Contents::OtherGpt);
    Disk { instance, ..d }
}

#[test]
fn twins_without_a_serial_are_told_apart() {
    let at = |n: u8| place(&twin(n));
    assert_eq!((&*at(0), &*at(1)), ("NVMe, nvme0, no serial", "NVMe, nvme1, no serial"));
    let second = Disk { unit: 2, ..twin(1) };
    assert_eq!(place(&second), "NVMe, nvme1-2, no serial");
    let list = |b| {
        let s = State { disks: vec![twin(0), twin(b)], ..state(Screen::Disks) };
        full_frame(&s, 1280, 720, None).px
    };
    assert!(list(0) != list(1), "the list shows which");
    let l = layout(1280, 720);
    let top = ((l.body_y + l.px(130)) * 1280) as usize;
    let chosen = |n| {
        let mut s = confirm(Contents::OtherGpt, "");
        s.disks[0] = twin(n);
        full_frame(&s, 1280, 720, None).px[..top].to_vec()
    };
    assert!(chosen(0) != chosen(1), "the confirm screen shows which");
}

#[test]
fn a_controller_with_no_disk_is_not_called_one() {
    let none = Disk { device: None, size: 0, block: 0, identity: None, ..twin(0) };
    assert_eq!(name(&Disk { driver: Driver::Ahci, ..none }), "SATA controller");
    let mute = Disk { identity: None, ..twin(0) };
    assert_eq!(name(&mute), "NVMe disk");
}

/// The widest name a drive can give stops short of its size.
#[test]
fn a_name_is_cut_before_the_size() {
    let l = layout(1280, 720);
    let from = l.col_x + l.col_w - width(&l, "512.1 GB", Style::Body) - l.px(8);
    let shown = |model: &str| -> Vec<u32> {
        let d = disk(Driver::Nvme, model, "S1", 512_110_190_592, Contents::OtherGpt);
        let s = State { disks: vec![d], ..state(Screen::Disks) };
        let shot = full_frame(&s, 1280, 720, None);
        (0..l.keys_y).flat_map(|y| shot.px[(y * 1280 + from) as usize..][..200].to_vec()).collect()
    };
    assert!(shown(&"W".repeat(40)) == shown("A"));
}
