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
//! Steps 2 and 3 of a staged load (ADR 0004, checks page), before anything is
//! taken: the parent named and bound by rule 4, its class from its caps and
//! the name of its account, never a pid; every length within its bound and
//! the image within its class and within the share it can ever be charged.

use alloc::sync::Arc;

use super::super::parent;
use super::super::request::CapsuleLoadRequest;
use super::super::stage::{self, AccountOf, StageAccount, Token};
use super::super::stage_bounds::{Class, Pages};
use super::class::{class_of, fits};
use super::records;
use crate::kernel_core::process_spawn::capsule_spawn::AttestedParent;
use crate::syscall::microkernel::errnos::{ERRNO_INVAL, ERRNO_NOMEM, ERRNO_PERM};

// The open bound of the books is the heap bound of every other load.
const _: () = assert!(super::super::stage_bounds::OPEN_BYTES_MAX == super::super::bounds::ELF_MAX);

/// What steps 2 and 3 admit of a call: the parent, its class, the name of
/// its account and the frames. No heap: it lives across the yields of the
/// stage, where a thread killed parks and never drops it.
pub(super) struct Call {
    pub(super) parent: AttestedParent,
    pub(super) class: Class,
    pub(super) account: Token,
    pub(super) pages: Pages,
}

impl AccountOf for Call {
    fn token(&self) -> Token {
        self.account
    }

    /// The account of the parent, asked again at each admit of the take:
    /// none once the pid names another process, whose account has another
    /// name.
    fn account(&self) -> Option<Arc<StageAccount>> {
        let named = crate::process::get_process(self.parent.pid())?;
        let account = &named.stage_account;
        (account.token() == self.account).then(|| Arc::clone(account))
    }
}

/// The call admitted and the bytes of its image: EPERM for a parent rule 4
/// does not bind, EINVAL past a bound, ENOMEM past the share of the class.
pub(super) fn admit(req: &CapsuleLoadRequest) -> Result<(Call, usize), i64> {
    let parent = parent::before_copies(req.on_behalf_of)?.ok_or(ERRNO_PERM)?;
    let class = class_of(crate::process::caps::bits(parent.pid()).ok_or(ERRNO_PERM)?);
    let account =
        crate::process::get_process(parent.pid()).ok_or(ERRNO_PERM)?.stage_account.token();
    records::lengths(req)?;
    let len = usize::try_from(req.elf_len).map_err(|_| ERRNO_INVAL)?;
    let pages = Pages::of_image(class, len).ok_or(ERRNO_INVAL)?;
    fits(class, pages, stage::usable()).then_some(()).ok_or(ERRNO_NOMEM)?;
    Ok((Call { parent, class, account, pages }, len))
}
