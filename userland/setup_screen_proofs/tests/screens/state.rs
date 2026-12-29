// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Setup state with a deterministic framebuffer and no live service calls.

use setup_screen_proofs::host::HostState;
use setup_screen_proofs::keyless::{Keyless, Quiet};
use setup_screen_proofs::lock::LockStep;
use setup_screen_proofs::name::NameState;
use setup_screen_proofs::network::NetState;
use setup_screen_proofs::qwen::QwenState;
use setup_screen_proofs::render::screens::appearance::DESKTOP_DEFAULT;
use setup_screen_proofs::server::step::Navigation;
use setup_screen_proofs::state::Context;

pub fn context(base: u64, width: u32, height: u32, step: u8) -> Context {
    Context {
        base,
        back: 0,
        art: 0,
        art_due: false,
        previews: Default::default(),
        commits: Default::default(),
        width,
        height,
        stride: width * 4,
        compositor_port: 0,
        router_port: 0,
        policy_port: 0,
        step,
        spots: Default::default(),
        navigation: Navigation::default(),
        kbd_sel: 0,
        tz_off: 0,
        mode_sel: 0,
        mode_confirmed: 0,
        install_boot: false,
        keeps_nothing: false,
        name: NameState::new(),
        host: HostState::new(),
        wall_sel: DESKTOP_DEFAULT,
        wall_desktop: DESKTOP_DEFAULT,
        walls_kept: nonos_policy_proto::wallpapers_kept::ALL,
        local_sel: 0,
        local_was: false,
        local_pending: false,
        store_late: false,
        late_kept: None,
        asking_again: None,
        asked_in_settings: false,
        keeping: None,
        net: NetState::new(),
        route_sel: 0,
        qwen: QwenState {
            memory: None,
            fit: Vec::new(),
            session_fit: Vec::new(),
            disk: false,
            pending: false,
            tcg: false,
            picked: None,
        },
        apps_present: 0,
        apps_off: 0,
        apps_sel: 0,
        unsaved: 0,
        unsaved_told: false,
        lock: LockStep::new(),
        // A person at a keyboard that has sent a key; keyless.rs starts
        // from none.
        keyless: Keyless {
            quiet: Quiet { key_seen: true, ..Quiet::default() },
            ..Keyless::default()
        },
    }
}
