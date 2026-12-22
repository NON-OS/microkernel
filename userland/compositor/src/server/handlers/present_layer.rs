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

//! OP_PRESENT_LAYER and OP_PRESENT_LAYER_PARTS: a present to the sender's
//! layer showing a named handle, whole or by the boxes of a parts block,
//! taken as any present is (present.rs).

use crate::protocol::{Request, E_INVAL};
use crate::server::respond;
use crate::state::present_rule::present_on;
use crate::state::Context;

use super::present::take;

/// OP_PRESENT_LAYER: the same, for the sender's layer showing the named
/// handle, so a client with a window per layer in one band names each.
pub fn handle_layer(
    ctx: &mut Context,
    sender: u32,
    req: &Request,
    body: &[u8],
    tx: &mut [u8],
) -> Result<(), &'static str> {
    let Some((shown, on)) = crate::requests::present::present_layer(body) else {
        return respond::status(sender, req, E_INVAL, tx);
    };
    take(ctx, sender, req, tx, (shown, None), |scene, changed| {
        present_on(scene, sender, shown.z, on, shown.handle, changed)
    })
}

/// OP_PRESENT_LAYER_PARTS: OP_PRESENT_LAYER repainting only the boxes its
/// parts block names inside its changed box.
pub fn handle_layer_parts(
    ctx: &mut Context,
    sender: u32,
    req: &Request,
    body: &[u8],
    tx: &mut [u8],
) -> Result<(), &'static str> {
    let Some((shown, on, parts)) = crate::requests::present::present_layer_parts(body) else {
        return respond::status(sender, req, E_INVAL, tx);
    };
    take(ctx, sender, req, tx, (shown, Some(parts)), |scene, changed| {
        present_on(scene, sender, shown.z, on, shown.handle, changed)
    })
}
