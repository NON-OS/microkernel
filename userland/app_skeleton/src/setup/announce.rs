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

use nonos_libc::mk_idle_ms;

use crate::app::AppManifest;
use crate::clients::wm;
use crate::clients::wm::WindowPlacement;
use crate::discover::Peers;

use super::patience::WINDOW_OPEN;
use super::request_id::bump;
use super::submit_scene::submit_scene;

/// Open the window with the window manager: the rect it answers, which may
/// differ in size from the manifest's when `halves` lets it take a half.
pub(super) fn ask_open(
    peers: &Peers,
    manifest: &AppManifest,
    halves: bool,
    request_id: &mut u32,
) -> Result<WindowPlacement, &'static str> {
    open_with_retry(peers, manifest, halves, request_id)
}

/// Show the window's first buffer at `placement`; a refusal closes the
/// window it opened.
pub(super) fn show(
    peers: &Peers,
    manifest: &AppManifest,
    surface_handle: u64,
    request_id: &mut u32,
    placement: WindowPlacement,
) -> Result<(), &'static str> {
    if let Err(e) = submit_scene(peers, surface_handle, request_id, placement) {
        let _ = wm::window_close(peers.wm, bump(request_id), manifest.window_id);
        return Err(e);
    }
    Ok(())
}

/// The window manager stacked the window on top as it opened, and told the
/// compositor while it held no layer for it; a window raised before the
/// first submit landed is then over it in the window manager, while the
/// compositor puts the new layer on top of every other. Raised again once
/// its layer is in, both stack it the same way, as a restore does. Asked
/// after the first frame (runner/boot_steps.rs).
pub(crate) fn raise_window(peers: &Peers, manifest: &AppManifest, request_id: &mut u32) {
    let _ = wm::window_raise(peers.wm, bump(request_id), manifest.window_id);
}

fn open_with_retry(
    peers: &Peers,
    manifest: &AppManifest,
    halves: bool,
    request_id: &mut u32,
) -> Result<WindowPlacement, &'static str> {
    let mut last = "wm open failed";
    for attempt in 0..WINDOW_OPEN.attempts {
        if attempt > 0 {
            mk_idle_ms(WINDOW_OPEN.rest_ms);
        }
        match wm::window_open(
            peers.wm,
            bump(request_id),
            manifest.window_id,
            manifest.kind as u32 | if halves { wm::TAKES_HALF } else { 0 },
            manifest.initial_x,
            manifest.initial_y,
            manifest.width,
            manifest.height,
        ) {
            Ok(p) => return Ok(p),
            Err(e) => last = e,
        }
    }
    Err(last)
}
