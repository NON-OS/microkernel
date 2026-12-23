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

//! The request a disk refused is shown for the job it stopped, not for the
//! next one. Alone in its process: the last refusal is one for the program,
//! and the screens drawn beside it would show it.

#[path = "screens/machine.rs"]
mod machine;

use install_screen_proofs::install::job::start;
use install_screen_proofs::install::state::Screen;
use nonos_blk_client::{last_refusal, Contents};

#[test]
fn a_new_job_forgets_what_a_disk_refused_the_last_one() {
    let device = machine::samsung(Contents::Blank).device.expect("a device");
    assert!(device.read(0, &mut [0; 512]).is_err(), "nothing answers on the host");
    assert!(last_refusal().is_some(), "it is kept for the screen that says why");
    let mut s = machine::state(Screen::Confirm);
    assert!(start(&mut s).is_err(), "no plan was made");
    assert!(last_refusal().is_none());
}
