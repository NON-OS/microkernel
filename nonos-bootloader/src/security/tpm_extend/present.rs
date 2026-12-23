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

use uefi::table::boot::{BootServices, OpenProtocolAttributes, OpenProtocolParams, SearchType};
use uefi::Identify;

use crate::security::tpm_types::{Tcg2BootServiceCapability, Tcg2Protocol};

/// Whether the firmware shows a TPM 2.0. Some firmware keeps the protocol with
/// no TPM behind it and says so in its capability; a capability that cannot be
/// read is no such answer, and the TPM then counts as there.
pub fn tpm_present(bs: &BootServices) -> bool {
    let Ok(handles) = bs.locate_handle_buffer(SearchType::ByProtocol(&Tcg2Protocol::GUID)) else {
        return false;
    };
    let Some(&handle) = handles.first() else { return false };
    let params = OpenProtocolParams { handle, agent: bs.image_handle(), controller: None };
    // SAFETY: GetProtocol borrows the interface of the TCG2 of the firmware,
    // which stays installed while boot services run; dropped in this function.
    let proto =
        unsafe { bs.open_protocol::<Tcg2Protocol>(params, OpenProtocolAttributes::GetProtocol) };
    let Ok(proto) = proto else { return true };
    let tcg2 = &*proto as *const Tcg2Protocol as *mut Tcg2Protocol;
    // SAFETY: a record of integers alone, for which zero is a value.
    let mut cap: Tcg2BootServiceCapability = unsafe { core::mem::zeroed() };
    cap.size = core::mem::size_of::<Tcg2BootServiceCapability>() as u8;
    // SAFETY: the interface opened above, and a record whose size field says
    // how much of it the firmware may write.
    let status = unsafe { ((*tcg2).get_capability)(tcg2, &mut cap) };
    !status.is_success() || cap.tpm_present_flag != 0
}
