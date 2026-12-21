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

//! `vt-session [cols rows]`: the protocol of the library on stdin and
//! stdout, for an 80 by 24 terminal unless told otherwise.

fn main() {
    let args: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let (cols, rows) = match args[..] {
        [c, r] => (c, r),
        _ => (80, 24),
    };
    let (stdin, stdout) = (std::io::stdin(), std::io::stdout());
    if let Err(e) = terminal_vttest::serve(&mut stdin.lock(), &mut stdout.lock(), cols, rows) {
        eprintln!("vt-session: {e}");
        std::process::exit(1);
    }
}
