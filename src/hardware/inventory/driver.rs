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

//! `family_driver`: the driver capsule name that serves each
//! `HardwareFamily`, or `None` when no driver exists.

use super::family::HardwareFamily::{self, *};

pub fn family_driver(family: HardwareFamily) -> Option<&'static str> {
    Some(match family {
        StorageNvme => "driver_nvme",
        StorageAhci => "driver_ahci",
        StorageEmmc | StorageSdhci => "driver_sdhci",
        StorageUfs => "driver_ufs",
        StorageUsbMsc => "driver_usb_msc",
        StorageVirtioBlk => "driver_virtio_blk",
        StorageIde => "driver_piix_ide",
        StorageVirtioScsi => "driver_virtio_scsi",
        StorageBuslogic => "driver_buslogic",
        StorageMpt => "driver_mpt",
        StorageVmwarePvscsi => "driver_pvscsi",
        NetworkVirtio => "driver_virtio_net",
        NetworkE1000 => "driver_e1000",
        NetworkE1000e => "driver_e1000e",
        NetworkIgb => "driver_igb",
        NetworkIgc => "driver_igc",
        NetworkIxgbe => "driver_ixgbe",
        NetworkRtl8139 => "driver_rtl8139",
        NetworkRtl8169 => "driver_rtl8169",
        NetworkPcnet => "driver_pcnet",
        NetworkVmxnet3 => "driver_vmxnet3",
        NetworkTulip => "driver_tulip",
        NetworkRtl8821ce => "driver_rtl8821ce",
        NetworkRtl8822ce => "driver_rtl8822ce",
        NetworkMt7921 => "driver_mt7921",
        NetworkRtl8852be => "driver_rtl8852be",
        NetworkIwlwifi => "driver_iwlwifi",
        DisplayVirtioGpu => "driver_virtio_gpu",
        // It keeps the mode of the firmware until the compositor asks for another
        // and serves the display wire, so the compositor moves from the GOP
        // blit to it without losing the screen.
        DisplayBga => "driver_bga",
        DisplayVmwareSvga => "driver_vmware_svga",
        // Haswell on; it leaves at once, claiming nothing, on a generation
        // its id tables do not cover.
        DisplayNativeIntel => "driver_intel_display",
        AudioAc97 => "driver_ac97",
        InputVmmdev => "driver_vmmdev",
        UsbXhci => "driver_xhci",
        UsbUhci => "driver_uhci",
        UsbEhci => "driver_ehci",
        UsbOhci => "driver_ohci",
        InputPs2 => "driver_ps2_input",
        InputUsbHid => "driver_usb_hid",
        InputI2cHid => "driver_i2c_hid",
        InputVirtio => "driver_virtio_input",
        AudioHda => "driver_hda",
        SerialI2c => "driver_i2c_pci",
        SerialSmbus => "driver_smbus",
        SerialSpi => "driver_spi",
        _ => return None,
    })
}
