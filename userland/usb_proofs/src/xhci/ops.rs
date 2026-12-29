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

//! The controller driver's calls the binding code makes: a report
//! descriptor read goes to `report_desc`; a slot is always free,
//! unless `plug` is armed.

use super::{report_desc, Setup};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XhciClientError {
    Busy,
    Status(i32),
    /// driver.xhci0 gave no answer in the bound of a call.
    TimedOut,
}

/// As the driver's: a call with no answer.
pub fn missed(e: &XhciClientError) -> bool {
    *e == XhciClientError::TimedOut
}

pub fn control_transfer(
    _xhci_port: u32,
    _slot: u8,
    setup: Setup,
    data: &mut [u8],
) -> Result<usize, XhciClientError> {
    match (setup.request_type, setup.request) {
        // SET_PROTOCOL to an interface, STALLed as E_PIPE.
        (0x21, 0x0B) if report_desc::stalls_boot() => Err(XhciClientError::Status(-32)),
        // GET_DESCRIPTOR(Report) to an interface.
        (0x81, 0x06) if setup.value == 0x2200 => Ok(report_desc::give(data, setup.length)),
        _ => Ok(0),
    }
}

/// An OUT control transfer, kept as (slot, setup, stage) for `sent_out`;
/// answered with `refuse_out`'s status when one is set.
pub fn control_out(
    _xhci_port: u32,
    slot: u8,
    setup: Setup,
    data: &[u8],
) -> Result<(), XhciClientError> {
    OUT.with(|o| o.borrow_mut().push((slot, setup, data.to_vec())));
    match REFUSE_OUT.with(std::cell::Cell::get) {
        0 => Ok(()),
        s => Err(XhciClientError::Status(s)),
    }
}

thread_local! {
    static OUT: std::cell::RefCell<Vec<(u8, Setup, Vec<u8>)>> = const { std::cell::RefCell::new(Vec::new()) };
    static REFUSE_OUT: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

/// The OUT control transfers asked since the last take.
pub fn sent_out() -> Vec<(u8, Setup, Vec<u8>)> {
    OUT.with(|o| core::mem::take(&mut *o.borrow_mut()))
}

/// Every OUT control transfer from now on is answered with `status` (0: taken).
pub fn refuse_out(status: i32) {
    REFUSE_OUT.with(|r| r.set(status));
}

pub fn enable_slot(_xhci_port: u32) -> Result<u8, XhciClientError> {
    #[cfg(test)]
    if let Some(r) = super::plug::enable_slot() {
        return r;
    }
    Ok(2)
}

pub fn disable_slot(_xhci_port: u32, _slot: u8) {
    #[cfg(test)]
    super::plug::disable_slot(_slot);
}
