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

pub const OP_HEALTHCHECK: u16 = 0x0001;
pub const OP_TRAY_REGISTER: u16 = 0x0002;
pub const OP_TRAY_UPDATE: u16 = 0x0003;
pub const OP_TRAY_REMOVE: u16 = 0x0004;
pub const OP_NOTIFY: u16 = 0x0005;
/// Open the Launchpad and its search, or close it; with no dock there is no
/// Launchpad, and the op is answered as one the shell does not serve.
pub const OP_SPOTLIGHT_OPEN: u16 = 0x0006;
pub const OP_OPEN_WITH: u16 = 0x0007;
pub const OP_TAKE_OPEN_ARG: u16 = 0x0008;
/// From Settings only: the accessibility of one output, passed to the compositor.
pub const OP_ACCESSIBILITY: u16 = 0x0009;
/// From Settings only: the accessibility of one output as the compositor has it.
pub const OP_ACCESSIBILITY_GET: u16 = 0x000A;
/// From Settings only: mirror or extend, passed to the compositor.
pub const OP_DISPLAY_LAYOUT: u16 = 0x000B;
/// From Settings only: the scale of one output, passed to the compositor.
pub const OP_DISPLAY_SCALE: u16 = 0x000C;
/// From Settings only: the displays as the compositor lays them out now.
pub const OP_DISPLAY_ARRANGEMENT: u16 = 0x000D;
pub const OP_DISPLAY_BRIGHTNESS: u16 = 0x000E;
/// The freshly loaded app of the asker given its focus frame (focus_child.rs).
pub const OP_FOCUS_CHILD: u16 = 0x000F;
/// From app.linux.run only: a package whose program is for a terminal, run
/// in the Terminal instead of with no window (run_linux.rs).
pub const OP_RUN_LINUX: u16 = 0x0010;
/// From Settings: open the passphrase prompt.
pub const OP_LOCK_PROMPT: u16 = 0x0011;
/// From Settings: whether a passphrase is set.
pub const OP_LOCK_STANDING: u16 = 0x0012;
/// From app.linux.run only: the package the run started for, so the dock
/// awaits its window as the tile the package names (linux_window.rs).
pub const OP_LINUX_WINDOW: u16 = 0x0013;
/// From the Marketplace only: ask the person to trust a developer key, and
/// on a click on Trust hand it to the market (server/handlers/trust_key).
pub const OP_ASK_TRUST_KEY: u16 = 0x0016;
/// From a Terminal window only, on a development image built with
/// scene-direct: one scene request line, an app window placed to an exact
/// rectangle (scene.rs). 0x0014 and 0x0015 are the launch ops of
/// nonos_launch_proto on this same endpoint, and 0x0016 is OP_ASK_TRUST_KEY.
#[cfg(feature = "scene-direct")]
pub const OP_SCENE: u16 = 0x0017;
/// From the Marketplace only: ask the person to post a review they wrote
/// there, and on a click on Post hand it to the market to sign
/// (server/handlers/review_ask).
pub const OP_ASK_REVIEW: u16 = 0x0018;
/// From the Marketplace only: ask the person to stop trusting a developer
/// key, and on a click on Stop trusting take it back from the market, the
/// same prompt as OP_ASK_TRUST_KEY in its other sense.
pub const OP_ASK_UNTRUST_KEY: u16 = 0x0019;
