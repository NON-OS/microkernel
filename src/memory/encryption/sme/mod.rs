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

//! AMD SME support: its constants and MSR read, enable and init, and the
//! C-bit page encrypt, decrypt and test helpers.

mod constants;
mod enable_sme;
mod init_sme;
mod is_page_encrypted;
mod rdmsr;
mod sme_decrypt_page;
mod sme_encrypt_page;

pub use enable_sme::enable_sme;
pub use init_sme::init_sme;
pub use is_page_encrypted::is_page_encrypted;
pub use sme_decrypt_page::sme_decrypt_page;
pub use sme_encrypt_page::sme_encrypt_page;
