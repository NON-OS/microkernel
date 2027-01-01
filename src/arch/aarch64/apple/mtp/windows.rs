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

//! The register windows of MTP (arch::fdt::find::mtp), at the device alias
//! the boot mapped each at (`mmu::boot_devices`) before any driver ran.

use crate::arch::aarch64::mmu::pointer::device;
use crate::arch::fdt::find::mtp::MtpInfo;

use super::super::asc_cpu_window::AscCpuWindow;
use super::super::asc_window::AscWindow;
use super::super::dockchannel::Channel;
use super::super::dockchannel_window::ChannelWindow;
use super::super::mtp_state::Off;

pub(super) struct Windows {
    pub mailbox: AscWindow,
    pub channel: Channel<ChannelWindow>,
    pub asc: AscCpuWindow,
}

fn mapped(window: (u64, u64)) -> (u64, u64) {
    (device::<u8>(window.0, 0) as u64, window.1)
}

pub(super) fn windows(info: &MtpInfo) -> Result<Windows, Off> {
    let asc = info.asc.ok_or(Off::NoAsc)?;
    let (va, len) = mapped(info.mailbox);
    // SAFETY: the boot mapped the window of the mailbox as device memory at
    // this alias (`mmu::boot_devices`), and it stays mapped.
    let mailbox = unsafe { AscWindow::new(va, len) };
    let (config, data) = (mapped(info.config), mapped(info.data));
    // SAFETY: the boot mapped both DockChannel windows as device memory at
    // these aliases (`mmu::boot_devices`), and they stay mapped.
    let channel = unsafe { ChannelWindow::new(config, data) };
    let (va, len) = mapped(asc);
    // SAFETY: the boot mapped the ASC window as device memory at this alias
    // (`mmu::boot_devices`), and it stays mapped.
    let asc = unsafe { AscCpuWindow::new(va, len) };
    let channel = channel.and_then(|c| Channel::new(c, info.fifo));
    match (mailbox, channel, asc) {
        (Some(mailbox), Some(channel), Some(asc)) => Ok(Windows { mailbox, channel, asc }),
        _ => Err(Off::Windows),
    }
}
