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

use super::{MenubarState, TaskbarState, ToastQueue, TrayTable};

pub struct Context {
    /// The services' ports (`ctx/ports.rs`).
    pub ports: crate::state::ctx::ports::Ports,
    /// Where the shell stands with its peers (`ctx/links.rs`).
    pub links: crate::state::ctx::links::Links,
    pub width: u32,
    pub height: u32,
    /// Output 0's size while the displays are extended, None otherwise
    /// (`state/main_display.rs`); `main()` reads it.
    pub main: Option<(u32, u32)>,
    /// Drawing pixels per logical pixel, in quarters (`state::scale`).
    pub scale: u32,
    pub stride: u32,
    /// The surface every painter draws on. It is the chrome surface, over
    /// the windows, except while the icons of the desktop are painted onto the
    /// desk surface under them (render/chrome.rs paint_desk).
    pub backing_va: u64,
    /// The two surfaces of the shell, both the size of the display, each kept as
    /// two to flip between (`ctx/flip.rs`): the desk in the compositor band
    /// under every application window, with the icons of the desktop, and the
    /// chrome in the band over every window, with the menubar, the dock,
    /// menus, the Launchpad, toasts and dialogs.
    pub desk: crate::state::ctx::flip::Flip,
    pub chrome: crate::state::ctx::flip::Flip,
    /// The off-screen frame the paint of each surface is drawn in before it is
    /// copied over the surface (render/whole_frame.rs), kept between paints.
    pub back: alloc::vec::Vec<u32>,
    /// Whether the heap last refused that frame (render/back_refused.rs).
    pub back_refused: crate::render::back_refused::BackRefused,
    /// The rows a band frame being painted clears and copies, None for a
    /// frame drawn whole (render/band_frame.rs).
    pub band: Option<crate::render::band_frame::Rows>,
    /// The rows each surface's two backings may differ in.
    pub apart: crate::render::band_frame::Apart,
    pub tray: TrayTable,
    pub taskbar: TaskbarState,
    #[cfg(feature = "desktop-dock")]
    pub launchpad_ui: crate::state::ctx::launchpad_ui::LaunchpadUi,
    /// The tools of this image, read from argv at start (state::tools_here).
    pub tools_here: crate::state::tools_here::ToolsHere,
    pub toasts: ToastQueue,
    /// How far the toasts are on screen (`ctx/toast_view.rs`).
    pub toast_view: crate::state::ctx::toast_view::ToastView,
    /// What the shell last read of the system (`ctx/readings.rs`).
    pub readings: crate::state::ctx::readings::Readings,
    /// The apps of the capsule store (`ctx/store_apps.rs`).
    pub store_apps: crate::state::ctx::store_apps::StoreApps,
    pub next_request_id: u32,
    /// Entries at the VFS root, shown as icons on the desktop. Loaded lazily
    /// once the vfs_pool service is up, then refreshed after the shell mutates it.
    pub desktop_items: alloc::vec::Vec<crate::vfs_client::Entry>,
    /// Which menu-bar title is open, and the pointer over its drop-down.
    pub menubar: MenubarState,
    /// The bar's status icon the pointer rests on, whose tooltip shows
    /// (render/topbar/tip.rs).
    pub bar_tip: Option<crate::state::indicators::battery_text::BarIcon>,
    /// The desktop menu, rename and drag (`ctx/desk_ui.rs`).
    pub desk_ui: crate::state::ctx::desk_ui::DeskUi,
    /// What waits on another process or a person (`ctx/pending.rs`).
    pub pending: crate::state::ctx::pending::Pending,
    /// The chrome band and the secure attention chord (`state/trusted.rs`).
    pub trusted: crate::state::trusted::Trusted,
    /// Which of the open dialog two buttons the keyboard is on.
    pub dialog_focus: crate::state::dialog_keys::DialogFocus,
    /// The pointer over the prompt that is up, which lights the button under it.
    pub prompt_pointer: nonos_toolkit::widgets::Pointer,
    /// The pointer over the tiles of the dock and the page tabs of the Launchpad,
    /// which lights the one under it.
    pub tile_pointer: nonos_toolkit::widgets::Pointer,
    /// The window switcher order and run (`ctx/switch`).
    pub switch: crate::state::ctx::switch::SwitchOrder,
    /// The shape of the pointer over the chrome (`ctx/pointer_shape.rs`).
    pub pointer_shape: crate::state::ctx::pointer_shape::PointerShape,
    /// The lock screen, its passphrase prompts and the verifier standing
    /// (`state/lock/`).
    pub lock: crate::state::lock::Lock,
    /// The kept release roots: the hand-over to the keyring and the
    /// generation on the disk (`state/roots/`).
    pub roots: crate::state::roots::Roots,
    /// The colours the shell paints with, worked out from the theme at the
    /// start of every paint (render/chrome/frame.rs paint_chrome_in).
    pub palette: crate::render::palette::ShellPalette,
    /// The logo scaled to the sizes it is drawn at (`ctx/logo_kept.rs`).
    pub logo: core::cell::RefCell<crate::state::ctx::logo_kept::LogoKept>,
}

impl Context {
    /// The width and height of the display the bar is on.
    pub fn main(&self) -> (u32, u32) {
        crate::state::main_display::main_size(self.main, (self.width, self.height))
    }

    /// Take `main` as the main display, and the scale the shell draws at
    /// from it: a taller second display beside it leaves the bar as it was.
    pub fn set_main(&mut self, main: Option<(u32, u32)>) {
        self.main = main;
        let (w, h) = self.main();
        self.scale = crate::state::scale::quarters_for(w, h);
    }
}
