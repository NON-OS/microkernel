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

//! The registry names behind each role.

/// The endpoints of the wallet: its first window and the later ones.
pub const WALLET: [&[u8]; 3] = [b"app.nonos_wallet", b"app.nonos_wallet.1", b"app.nonos_wallet.2"];

/// Who may start and follow an escrow order: the
/// wallet and the store. ORDER_REFUND is the wallet alone.
pub const BUYERS: [&[u8]; 4] =
    [b"app.store", b"app.nonos_wallet", b"app.nonos_wallet.1", b"app.nonos_wallet.2"];

/// Who may ask which order the meter bought a listing with (OWNED): the
/// market install gate and the card of the store.
pub const GATE: [&[u8]; 2] = [b"market.index", b"app.store"];

/// capsule_nox_settle, the only reader of signed vouchers.
pub const SETTLE: [&[u8]; 1] = [b"nox_settle"];

/// Who may ask for a charge: the installer and the app store, for paid
/// installs after the person agreed, and the wallet. Nothing else: Linux
/// guests do not pay through capsule_linux, which hosts untrusted code.
pub const PAYERS: [&[u8]; 5] =
    [b"installer", b"app.store", b"app.nonos_wallet", b"app.nonos_wallet.1", b"app.nonos_wallet.2"];

/// Who may hand an order its K (ORDER_DELIVERED, the plan): the wallet, and
/// the installer that fetched the release.
pub const DELIVERERS: [&[u8]; 4] =
    [b"installer", b"app.nonos_wallet", b"app.nonos_wallet.1", b"app.nonos_wallet.2"];

/// The install role alone takes the plaintext of an order (op 18, the plan).
pub const INSTALL: [&[u8]; 1] = [b"app.linux.install"];

/// The store alone posts the names of a purchase (op 19/0, the plan) and asks
/// whether the channel of a listing takes one more install (op 21, FUNDED).
pub const STORE: [&[u8]; 1] = [b"app.store"];
