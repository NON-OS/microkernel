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

//! Where the Settlement keeps its orders, as Vyper 0.4.3 lays it out
//! (held to the compiler by tests/layout_orders.rs). Settle proves a paid
//! order from these slots, so they change only with the compiled contract.

/// NoxWorkSettlement `settle_orders.orders: HashMap[bytes32, Order]`, by
/// order id.
pub const SETTLE_ORDERS_SLOT: u64 = 11;

/// The Order members, as slots after the order base.
pub const SETTLE_ORDER_LISTING: u8 = 0;
pub const SETTLE_ORDER_BUYER: u8 = 1;
pub const SETTLE_ORDER_HELD_UNTIL: u8 = 2;
pub const SETTLE_ORDER_STATE: u8 = 3;
pub const SETTLE_ORDER_PRICE: u8 = 4;

/// settle_orders states run from HELD (1) to REFUNDED (4). A stored order
/// is never left in state 0, so 0 means there is no order.
pub const SETTLE_ORDER_STATE_MAX: u8 = 4;
