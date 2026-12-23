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

//! Which capsules the kernel setup choices leave off, whoever asks for them.

use crate::boot::handoff::types::setup::Choices;
use crate::services::registry::nics::{Link, NICS};

/* Playing and recording. */
const SOUND: [&str; 5] =
    ["driver.hda0", "driver.ac97_0", "driver.usb_audio0", "driver.usb_mic0", "audio.server"];
const CAMERA: &str = "driver.uvc0";
const BLUETOOTH: &str = "driver.bt_usb0";
const USB_DISK: &str = "driver.usb_msc0";
/* They write a disk through its driver, past the store the kernel guards. */
const INSTALLERS: [&str; 2] = ["app.install", "tool.install"];
/* Fetches models over the network. */
const NETWORK_TOOL: &str = "tool.model-fetch";

/// The choice that leaves `name` off, in words for the serial log.
pub(super) fn refused(c: &Choices, name: &str) -> Option<&'static str> {
    let card = NICS.iter().find(|(card, _)| *card == name).map(|(_, link)| *link);
    let network = card.is_some() || name.starts_with("net.") || name == NETWORK_TOOL;
    if network && !c.network() {
        return Some("the network is off");
    }
    if card == Some(Link::Wifi) && !c.wifi() {
        return Some("the network is wired only");
    }
    let is = |base| is_instance(name, base);
    if !c.sound() && SOUND.into_iter().any(is) {
        return Some("sound is off");
    }
    if !c.camera() && is(CAMERA) {
        return Some("the camera is off");
    }
    if !c.bluetooth() && is(BLUETOOTH) {
        return Some("Bluetooth is off");
    }
    if !c.usb_disks() && is(USB_DISK) {
        return Some("USB disks are off");
    }
    if c.keeps_nothing() && INSTALLERS.into_iter().any(is) {
        return Some("nothing is kept on a disk");
    }
    None
}

/* `name` is the capsule `base` or a numbered instance of it. */
fn is_instance(name: &str, base: &str) -> bool {
    name.strip_prefix(base).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}
