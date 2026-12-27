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

use crate::setup::prime::{overlay::Overlay, peers::Peers};
use crate::state::{new_taskbar_state, Context, ToastQueue, TrayTable};

pub fn build_context(
    peers: &Peers,
    overlay: &Overlay,
    desk: &Overlay,
    wallpaper_policy_sent: bool,
) -> Context {
    crate::state::indicators::battery::forget();
    Context {
        ports: crate::state::ctx::ports::Ports {
            compositor_port: peers.compositor_port,
            wm_port: peers.wm_port,
            input_router_port: peers.input_router_port,
            wallpaper_port: peers.wallpaper_port,
            policy_port: 0,
        },
        links: crate::state::ctx::links::Links {
            wallpaper_policy_sent,
            input_kind_mask: super::input_mask::SHELL_INPUT_MASK,
            input_ready: false,
            input_subscribed_pid: 0,
            compositor_pid: crate::setup::discover::compositor_pid().unwrap_or(0),
            wm_notify_ready: false,
            wm_subscribed_pid: 0,
            grab_held: Default::default(),
        },
        width: overlay.width,
        height: overlay.height,
        main: None,
        scale: crate::state::scale::quarters_for(overlay.width, overlay.height),
        stride: overlay.stride,
        backing_va: overlay.backing_va,
        desk: crate::state::ctx::flip::Flip::single(desk.backing_va),
        chrome: crate::state::ctx::flip::Flip::single(overlay.backing_va),
        back: alloc::vec::Vec::new(),
        back_refused: Default::default(),
        band: None,
        apart: crate::render::band_frame::Apart::new(),
        tray: TrayTable::new(),
        taskbar: new_taskbar_state(),
        #[cfg(feature = "desktop-dock")]
        launchpad_ui: crate::state::ctx::launchpad_ui::LaunchpadUi::new(),
        tools_here: crate::state::tools_here::ToolsHere::Unsaid,
        toasts: ToastQueue::new(),
        toast_view: crate::state::ctx::toast_view::ToastView::new(),
        readings: crate::state::ctx::readings::Readings::new(),
        store_apps: crate::state::ctx::store_apps::StoreApps::new(),
        next_request_id: 2,
        desktop_items: alloc::vec::Vec::new(),
        desk_ui: crate::state::ctx::desk_ui::DeskUi::new(),
        menubar: crate::state::new_menubar_state(),
        bar_tip: None,
        pending: crate::state::ctx::pending::Pending::new(),
        trusted: crate::state::trusted::Trusted::default(),
        dialog_focus: crate::state::dialog_keys::DialogFocus::new(),
        prompt_pointer: nonos_toolkit::widgets::Pointer::new(),
        tile_pointer: nonos_toolkit::widgets::Pointer::new(),
        switch: crate::state::ctx::switch::SwitchOrder::default(),
        pointer_shape: Default::default(),
        lock: Default::default(),
        roots: Default::default(),
        palette: crate::render::palette::current(),
        logo: Default::default(),
    }
}
