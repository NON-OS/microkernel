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

//! The screen that asked again, while the consent given is being kept on a
//! disk that answers late (keep/sure.rs): it says what is happening and how
//! long it can take, and takes no key.

use setup_screen_proofs::keep::sure::Sure;
use setup_screen_proofs::render::screens::local_software::KEEPING;
use setup_screen_proofs::server::order::LOCAL_SOFTWARE;

use crate::golden::check;
use crate::steps::frame;

const MODES: [(u32, u32); 2] = [(1920, 1080), (3840, 2160)];

#[test]
fn keeping_the_consent_says_so_until_it_is_decided() {
    for (w, h) in MODES {
        let asking = |ctx: &mut setup_screen_proofs::state::Context| {
            ctx.asking_again = Some(0);
            ctx.local_sel = 1;
        };
        let asked = frame(LOCAL_SOFTWARE, w, h, asking);
        let keeping = frame(LOCAL_SOFTWARE, w, h, |ctx| {
            asking(ctx);
            ctx.keeping = Some(Sure::new(b"/nonos/consent/local.token", &[7; 32], 0));
        });
        assert!(keeping.px != asked.px, "the keeping line draws at {w}x{h}");
        check("setup_13_software_keeping", &keeping);
    }
    let said = core::str::from_utf8(KEEPING).unwrap();
    assert!(said.contains("Keeping your choice") && said.contains("up to a minute"), "{said}");
}
