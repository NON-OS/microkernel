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

//! `nonos_vt` as the terminal of a program that runs under a pty the run
//! script holds: what the program writes comes in, what the terminal
//! answers goes back, and the screen is read out when asked. A line
//! protocol, so the script needs no binding to the emulator:
//!
//! - `D <n>` then n bytes: the program wrote them; the answer is `R <m>`
//!   then the m bytes the terminal replies (to a device attributes query,
//!   a cursor report), which the script writes back to the program.
//! - `S`: the answer is `T <m>` then the m bytes of the screen, one line
//!   a row, trailing blanks removed.
//!
//! Anything else, a frame past `MAX`, or a short frame ends the session:
//! the input is the run script, but a session that guesses never answers
//! for a terminal that was not fed.

use std::io::{BufRead, Write};

use nonos_vt::term::Term;

/// The most bytes one `D` frame may carry.
pub const MAX: usize = 1 << 20;

/// Serve the protocol on `input` and `output` for a terminal of `cols` by
/// `rows`, until the input ends or breaks the protocol.
pub fn serve(
    input: &mut impl BufRead,
    output: &mut impl Write,
    cols: usize,
    rows: usize,
) -> std::io::Result<()> {
    let mut term = Term::new(cols, rows, 0);
    let mut line = String::new();
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            return Ok(());
        }
        match line.trim_end().split_once(' ').unwrap_or((line.trim_end(), "")) {
            ("D", n) => {
                let Some(n) = n.parse::<usize>().ok().filter(|&n| n <= MAX) else {
                    return Ok(());
                };
                let mut buf = vec![0; n];
                if input.read_exact(&mut buf).is_err() {
                    return Ok(());
                }
                term.feed(&buf);
                let reply = term.take_replies();
                writeln!(output, "R {}", reply.len())?;
                output.write_all(&reply)?;
            }
            ("S", "") => {
                let rows: Vec<String> =
                    term.screen_text().iter().map(|r| r.trim_end().to_string()).collect();
                let text = rows.join("\n");
                writeln!(output, "T {}", text.len())?;
                output.write_all(text.as_bytes())?;
            }
            _ => return Ok(()),
        }
        output.flush()?;
    }
}
