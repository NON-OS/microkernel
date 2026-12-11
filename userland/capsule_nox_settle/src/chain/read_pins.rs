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

//! Code evidence read from the same host and batch as the settlement views.

use alloc::vec::Vec;
use nonos_eth_rpc::string_field;
use nonos_eth_rpc::{hex_bytes, object_for_id, request_code, request_eth_call, request_storage};
use nonos_nox_config::{nox_version_matches, pin_matches, pinned_at, Pin};
use nonos_settle_proto::{view, view_calldata, EFBIG, ENOENT, EPROTO};

/// A configured target and the reply ids reserved for its runtime and proxy.
pub(super) struct ReadPin {
    pin: Pin,
    code: u64,
    proxy: Option<(u64, u64)>,
}

fn answer(bytes: &[u8], id: u64) -> Option<Vec<u8>> {
    hex_bytes(string_field(object_for_id(bytes, id)?, b"result")?)
}

impl ReadPin {
    /// Require every answer for this target before returning any view.
    pub(super) fn matches(&self, bytes: &[u8], hash: impl FnOnce(&[u8]) -> [u8; 32]) -> bool {
        let slot = if let Some((slot_id, version_id)) = self.proxy {
            if !answer(bytes, version_id).is_some_and(|v| nox_version_matches(&v)) {
                return false;
            }
            let Some(slot) = answer(bytes, slot_id) else { return false };
            Some(slot)
        } else {
            None
        };
        let Some(mut code) = answer(bytes, self.code) else { return false };
        pin_matches(&self.pin, slot.as_deref(), &mut code, hash)
    }
}

/// Append one set of reads per destination. Refuse any destination without a runtime pin.
pub(super) fn append(
    chain: u64,
    calls: &[([u8; 20], Vec<u8>)],
    parts: &mut Vec<Vec<u8>>,
) -> Result<Vec<ReadPin>, i32> {
    let mut pins: Vec<ReadPin> = Vec::new();
    for (to, _) in calls {
        if pins.iter().any(|read| read.pin.address == *to) {
            continue;
        }
        let pin = pinned_at(chain, to).filter(Pin::read).ok_or(ENOENT)?;
        let code = u64::try_from(parts.len()).ok().and_then(|n| n.checked_add(1)).ok_or(EFBIG)?;
        parts.push(request_code(&pin.code_at(), code));
        let proxy = if let Some(slot) = pin.slot() {
            let slot_id = code.checked_add(1).ok_or(EFBIG)?;
            let version_id = code.checked_add(2).ok_or(EFBIG)?;
            let version = view(5).and_then(|v| view_calldata(v, &[])).ok_or(EPROTO)?;
            parts.push(request_storage(to, &slot, slot_id));
            parts.push(request_eth_call(to, &version, version_id));
            Some((slot_id, version_id))
        } else {
            None
        };
        pins.push(ReadPin { pin, code, proxy });
    }
    Ok(pins)
}
