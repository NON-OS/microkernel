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

use nonos_libc::mk_uptime_ms;
use nonos_toolkit::decorations::{DecorationHit, FrameState};

use crate::app::App;
use crate::app::AppManifest;
use crate::discover::Peers;
use crate::setup::{ensure_input_subscription, open_window, raise_window, WindowBinding};

use super::boot_steps::{bring_up, Steps, Up};
use super::drag::DragState;
use super::prime_frame::prime_frame;

pub(super) use super::booted::BootedApp;

pub(super) const INITIAL_PAINT_ATTEMPTS: usize = 256;

pub(super) fn boot<A: App>(
    mut app: A,
    peers: &Peers,
    request_id: &mut u32,
) -> Result<BootedApp<A>, &'static str> {
    let manifest = app.manifest();
    let mut up = Live {
        app: &mut app,
        peers,
        request_id,
        manifest,
        least: (0, 0),
        halves: false,
        binding: None,
    };
    let Up { primed, input_ready } = bring_up(&mut up)?;
    let (manifest, least) = (up.manifest, up.least);
    let binding = up.binding.take().ok_or("wm open failed")?;
    Ok(BootedApp {
        app,
        manifest,
        binding,
        input_ready,
        input_beat_ms: mk_uptime_ms(),
        held: None,
        primed,
        maximized: false,
        minimized: false,
        saved: (0, 0, 0, 0),
        least,
        asks: super::asks::Asks::new(),
        drag: DragState::new(),
        focused: true,
        painted: (0, 0, FrameState { hover: DecorationHit::None, focused: true }, false),
        seen: super::canvas_rule::Seen::new(mk_uptime_ms()),
        #[cfg(feature = "runtime")]
        unstick: super::unstick_rule::Unstick::default(),
        #[cfg(feature = "runtime")]
        unshown: super::unshown_rule::Unshown::default(),
    })
}

/// The steps of boot_steps.rs, on the real peers.
struct Live<'a, A: App> {
    app: &'a mut A,
    peers: &'a Peers,
    request_id: &'a mut u32,
    manifest: AppManifest,
    /// The least size the window is made (min_size.rs `least`).
    least: (u32, u32),
    /// The window may open on a half of the screen (half_fit.rs).
    halves: bool,
    binding: Option<WindowBinding>,
}

impl<A: App> Steps for Live<'_, A> {
    fn fit(&mut self) {
        let named = self.app.min_size();
        (self.manifest, self.least, self.halves) =
            super::fit_display::fit_to_display(self.manifest, named, self.peers, self.request_id);
    }
    fn open(&mut self) -> Result<(), &'static str> {
        let binding = open_window(self.peers, &self.manifest, self.halves, self.request_id)?;
        let size = (binding.width, binding.height);
        let _ = crate::log_line::say(&crate::log_line::window_open(self.manifest.title, size));
        super::first_shown::window_opened();
        self.binding = Some(binding);
        Ok(())
    }
    fn theme(&mut self) {
        let _ = super::theme_follow::follow();
    }
    fn first_frame(&mut self) -> bool {
        let Some(binding) = self.binding.as_mut() else { return false };
        prime_frame(self.app, &self.manifest, binding, self.peers, self.request_id)
    }
    fn shown(&mut self, primed: bool) {
        let size = self.binding.as_ref().map_or((0, 0), |b| (b.width, b.height));
        super::first_shown::first_shown(primed, self.manifest.title, size);
    }
    fn raise(&mut self) {
        raise_window(self.peers, &self.manifest, self.request_id);
    }
    fn subscribe(&mut self) -> bool {
        ensure_input_subscription(self.peers.input_router, &self.manifest, self.request_id)
    }
    fn settle(&mut self) {
        if self.app.after_first_frame() {
            let _ = self.first_frame();
        }
    }
}
