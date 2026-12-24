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

//! Fifty windows opened and all closed, again and again: the window
//! manager's table and the compositor's scene hold every one while it is up,
//! give each slot back as it closes, and end each round as they began, so a
//! round more opens all fifty again, with the desktop shell up under and
//! over them as it is on a desk. What is shown is what a press hits at every
//! step, and with every window closed the screen is the shell's again.

use crate::runner::desk::Desk;

const WINDOWS: u32 = 50;
const ROUNDS: u32 = 4;
const SHELL: u32 = 7;

fn up(d: &Desk) -> (usize, usize) {
    (d.windows.windows().count(), d.scene.z_sorted_snapshot().1)
}

#[test]
fn fifty_windows_open_and_close_and_leave_nothing_behind() {
    let mut d = Desk::new(1920, 1080);
    #[cfg(feature = "desktop-dock")]
    d.open_shell(SHELL, (560, 1020, 800, 60));
    #[cfg(not(feature = "desktop-dock"))]
    d.open_shell(SHELL);
    let (start, desk) = (up(&d), d.screen.clone());
    let more = |n: usize| (start.0 + n, start.1 + n);
    for round in 0..ROUNDS {
        let pids: Vec<u32> = (0..WINDOWS).map(|i| 100 + i).collect();
        for (i, &pid) in pids.iter().enumerate() {
            let at = (i as u32 % 17) * 60;
            d.open(pid, (at, (i as u32 % 13) * 40 + 30, 640, 480), 0);
        }
        assert_eq!(up(&d), more(WINDOWS as usize), "round {round}: all up");
        d.assert_consistent(&format!("round {round}: fifty up"));
        // Closed in an order of their own: every third, then the rest.
        let (thirds, rest): (Vec<u32>, Vec<u32>) = pids.iter().partition(|&&p| p % 3 == 0);
        for (n, pid) in thirds.iter().chain(&rest).enumerate() {
            d.close(*pid);
            let left = WINDOWS as usize - n - 1;
            assert_eq!(up(&d), more(left), "round {round}: after {} closed", n + 1);
        }
        assert!(d.apps.is_empty(), "round {round}: an app is still counted");
        d.assert_consistent(&format!("round {round}: all closed"));
        assert_eq!(up(&d), start, "round {round}: not as it began");
        assert!(d.screen == desk, "round {round}: a closed window is still drawn");
    }
}
