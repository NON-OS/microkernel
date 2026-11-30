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

//! Taking ownership of this machine's TPM after an install (NKA-2026-006).
//! Until its owner and lockout authorisations are set, any system that can
//! reach the TPM can delete NØNOS's rollback floor. The kernel sets both to
//! values nobody keeps (`MkTpmOwner` SEAL), only for this installer, only on
//! a live boot, and only once the person said yes here.

mod answer;
mod offer;

pub use answer::{answer, Owned};
pub use offer::offered;
