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

use super::pcb::ProcessControlBlock;
use core::sync::atomic::Ordering;


impl ProcessControlBlock {
    pub fn capability_token(&self) -> crate::syscall::capabilities::CapabilityToken {
        (**self.capability_token.read()).clone()
    }

    /// The token, the allowlist derived from it and the revocation epoch,
    /// read in the order the gate depends on (`caps::authority::snapshot`).
    pub fn authority(&self) -> crate::process::caps::authority::Snapshot {
        crate::process::caps::authority::snapshot(&self.authority_cells())
    }

    pub(crate) fn authority_cells(&self) -> crate::process::caps::authority::Cells<'_> {
        crate::process::caps::authority::Cells {
            token: &self.capability_token,
            list: &self.syscall_allowlist,
            bits: &self.caps_bits,
            epoch: &self.revocation_epoch,
        }
    }

    #[inline]
    pub fn revocation_epoch(&self) -> u64 {
        self.revocation_epoch.load(Ordering::Acquire)
    }


    pub fn on_thread_exit(&self) {
        let clear_tid_ptr = self.clear_child_tid.load(Ordering::Acquire);
        if clear_tid_ptr != 0 {
            let _ = crate::usercopy::write_user_value::<u32>(clear_tid_ptr, &0);
        }
        if let Some(ref tg) = self.thread_group {
            tg.remove_thread(self.pid);
        }
    }

    pub fn reply_inbox(&self) -> Option<super::inbox_name::InboxName> {
        *self.reply_inbox.read()
    }

    /// False when the name is empty or longer than an inbox name may be. The
    /// caller fails the spawn: a process whose reply inbox was silently cut
    /// would have its replies routed to whatever the prefix matched.
    pub fn set_reply_inbox(&self, inbox: &str) -> bool {
        match super::inbox_name::InboxName::new(inbox) {
            Some(n) => {
                *self.reply_inbox.write() = Some(n);
                true
            }
            None => false,
        }
    }
}
