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

//! The large descriptors a touchpad `_CRS` is read for: I2cSerialBus, the
//! 7-bit slave address and its host controller (ACPI 6.x, 6.4.3.8), and
//! GpioInt, the first interrupt pin and its GPIO community (6.4.3.8.1).
//! Each reads the payload after the three-byte large header.

/// Serial bus type field value for I2C.
const SERIAL_BUS_TYPE_I2C: u8 = 0x01;

/// GPIO connection type value for an interrupt.
const GPIO_CONN_TYPE_INTERRUPT: u8 = 0x00;

/// The little-endian u16 at `at`, None when the payload is too short.
fn le16(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*data.get(at)?, *data.get(at.checked_add(1)?)?]))
}

/// Parse an I2C Serial Bus large descriptor's data payload (the bytes after the
/// three-byte large header) and return the 7-bit slave address.
///
/// Data layout (ACPI 6.x, I2C variant), offsets relative to `data[0]`:
///   0  RevisionId
///   1  ResourceSourceIndex
///   2  SerialBusType (1 = I2C)
///   3  GeneralFlags
///   4  TypeSpecificFlags (2 bytes)
///   6  TypeSpecificRevisionId
///   7  TypeSpecificDataLength (2 bytes)
///   9  ConnectionSpeed (4 bytes)
///   13 SlaveAddress (2 bytes)
///   15 ResourceSource (string, controller path) ...
pub(super) fn parse_i2c_serial_bus(data: &[u8]) -> Option<u16> {
    if *data.get(2)? != SERIAL_BUS_TYPE_I2C {
        return None;
    }
    let raw = le16(data, 13)?;
    // Mask to the 7-bit address; 10-bit addressing is not modeled here.
    Some(raw & 0x7F)
}

/// Parse the trailing NameSeg of an I2cSerialBus descriptor's ResourceSource:
/// the ACPI name of the host controller the device sits on (for example
/// `I2C4`). The ResourceSource follows the type-specific data, whose length is
/// declared at offset 7, so its start is computed rather than assumed.
pub(super) fn parse_i2c_controller(data: &[u8]) -> Option<[u8; 4]> {
    if *data.get(2)? != SERIAL_BUS_TYPE_I2C {
        return None;
    }
    let type_len = usize::from(le16(data, 7)?);
    let src = data.get(9usize.checked_add(type_len)?..)?;
    source_name_seg(src)
}

/// The trailing NameSeg of a GpioInt ResourceSource: the GPIO community the
/// pin belongs to (for example `GPO0`). ResourceSourceNameOffset, offset 14 in
/// the table of `parse_gpio_int`, counts from the lead byte as PinTableOffset.
pub(super) fn parse_gpio_controller(data: &[u8]) -> Option<[u8; 4]> {
    if *data.get(1)? != GPIO_CONN_TYPE_INTERRUPT {
        return None;
    }
    let name_offset = usize::from(le16(data, 14)?);
    let src = data.get(name_offset.checked_sub(3)?..)?;
    source_name_seg(src)
}

/// Parse a GPIO Connection large descriptor's data payload and return the first
/// interrupt pin number.
///
/// Data layout (ACPI 6.x GpioInt/GpioIo), offsets relative to `data[0]`:
///   0  RevisionId
///   1  GpioConnectionType (0 = Interrupt, 1 = IO)
///   2  GeneralFlags (2 bytes)
///   4  InterruptAndIoFlags (2 bytes)
///   6  PinConfiguration
///   7  OutputDriveStrength (2 bytes)
///   9  DebounceTimeout (2 bytes)
///   11 PinTableOffset (2 bytes)  -- relative to descriptor start (lead byte)
///   13 ResourceSourceIndex
///   14 ResourceSourceNameOffset (2 bytes)
///   16 VendorDataOffset (2 bytes)
///   18 VendorDataLength (2 bytes)
///
/// The pin table is an array of 16-bit pin numbers. PinTableOffset counts from
/// the lead byte, three bytes before `data`.
pub(super) fn parse_gpio_int(data: &[u8]) -> Option<u16> {
    if *data.get(1)? != GPIO_CONN_TYPE_INTERRUPT {
        return None;
    }
    let pin_table_offset = usize::from(le16(data, 11)?);
    let idx = pin_table_offset.checked_sub(3)?;
    le16(data, idx)
}

/// Extract the trailing NameSeg of a ResourceSource string region: the bytes up
/// to the first NUL terminator (or the whole region when none), split on the
/// last `.` of the ACPI path. None for an empty path.
fn source_name_seg(src: &[u8]) -> Option<[u8; 4]> {
    let end = src.iter().position(|&b| b == 0).unwrap_or(src.len());
    let path = &src[..end];
    if path.is_empty() {
        return None;
    }
    let seg_start = path.iter().rposition(|&b| b == b'.').map_or(0, |i| i + 1);
    let seg = &path[seg_start..];
    let mut out = [0u8; 4];
    let n = seg.len().min(4);
    out[..n].copy_from_slice(&seg[..n]);
    Some(out)
}
