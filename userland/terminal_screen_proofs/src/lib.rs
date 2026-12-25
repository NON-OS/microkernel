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

//! The Terminal as tools/app-start/run.sh starts it: the one
//! demo_screen_proofs mounts from capsule_terminal, over its libc
//! stand-in. tests/start_time times it as it first opens, on the street;
//! tests/start_time_shell as it opens on the shell, the prompt and the
//! splash in its first frame.

pub use demo_screen_proofs::term::Terminal;

/// The Terminal as it opens for one who left it on the shell: the prompt
/// in its first frame.
pub struct ShellFirst(Terminal);

impl ShellFirst {
    pub fn new() -> Self {
        let mut t = Terminal::new();
        demo_screen_proofs::tab_probe::open_on_shell(&mut t);
        ShellFirst(t)
    }
}

impl Default for ShellFirst {
    fn default() -> Self {
        Self::new()
    }
}

impl nonos_app_skeleton::App for ShellFirst {
    fn manifest(&self) -> nonos_app_skeleton::AppManifest {
        self.0.manifest()
    }
    fn on_event(&mut self, e: nonos_app_skeleton::InputEvent) -> nonos_app_skeleton::EventOutcome {
        self.0.on_event(e)
    }
    fn paint(&mut self, fb: &mut nonos_app_skeleton::PaintBuffer) {
        self.0.paint(fb)
    }
}
