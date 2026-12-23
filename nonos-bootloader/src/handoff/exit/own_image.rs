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

//! Where the firmware placed the image and the stack of this loader.

use uefi::proto::loaded_image::LoadedImage;
use uefi::table::boot::{BootServices, OpenProtocolAttributes, OpenProtocolParams};

use crate::arch::x86_64::cpu::stack_pointer;
use crate::paging::Own;

pub fn own(bs: &BootServices) -> Own {
    Own { image: own_image(bs), stack: stack_pointer() }
}

/// Base and size, or an empty range when the firmware does not say.
fn own_image(bs: &BootServices) -> (u64, u64) {
    let handle = bs.image_handle();
    let params = OpenProtocolParams { handle, agent: handle, controller: None };
    // SAFETY: GetProtocol borrows the record the firmware keeps on the handle
    // of this image for as long as it runs; it is only read.
    let image =
        unsafe { bs.open_protocol::<LoadedImage>(params, OpenProtocolAttributes::GetProtocol) };
    image.map_or((0, 0), |i| {
        let (base, size) = i.info();
        (base as u64, size)
    })
}
