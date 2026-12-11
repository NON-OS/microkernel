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

//! SMM handler enumeration: hashes 4 KiB at each region SMM entry point
//! with SHA-256, then `verify_handler_code` rehashes and compares.

use core::sync::atomic::Ordering;

use super::state::SmmManager;
use crate::arch::x86_64::smm::constants::SMM_ENTRY_OFFSET;
use crate::arch::x86_64::smm::error::SmmError;
use crate::arch::x86_64::smm::hw::read_smram;
use crate::arch::x86_64::smm::types::SmmHandler;

impl SmmManager {
    pub(crate) fn enumerate_handlers(&self) -> Result<(), SmmError> {
        let regions = self.regions.read();
        let mut handlers = self.handlers.write();

        for region in regions.iter() {
            let handler_entry = region.base + SMM_ENTRY_OFFSET;
            let Some(handler_code) = read_smram(handler_entry, 4096) else { continue };
            let hash = crate::crypto::hash::sha256(&handler_code);

            handlers.push(SmmHandler {
                entry_point: handler_entry,
                size: 4096,
                hash,
                verified: false,
                region_type: region.region_type,
            });
        }

        for handler in handlers.iter_mut() {
            handler.verified = self.verify_handler_code(handler);
            if handler.verified {
                self.stats.handlers_verified.fetch_add(1, Ordering::SeqCst);
            }
        }

        Ok(())
    }

    pub(crate) fn verify_handler_code(&self, handler: &SmmHandler) -> bool {
        if handler.entry_point == 0 || handler.size == 0 {
            return false;
        }

        let Some(current_code) = read_smram(handler.entry_point, handler.size as usize) else {
            return false;
        };
        let current_hash = crate::crypto::hash::sha256(&current_code);

        let mut matches = true;
        for i in 0..32 {
            if current_hash[i] != handler.hash[i] {
                matches = false;
            }
        }

        matches
    }
}
