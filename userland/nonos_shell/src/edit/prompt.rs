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

//! The prompt: two lines, the first saying who and where, the second where
//! the command is typed.
//!
//! ```text
//! ╭─ eK@nonos  ~/src  ✓ attested  exit 2
//! ╰─Ø ls -l
//! ```
//!
//! The first line holds the user and host, the working directory, the
//! machine's attestation when the host knows it, the number of jobs running
//! when there are any, and the last command's exit status when it failed.
//! On a terminal that cannot show UTF-8 the same prompt is drawn in ASCII
//! (`.-`, `'-$`, `ok`/`NOT`) and the brand reads NONOS. Every field passes
//! through the painter, which shows any control character escaped, so a
//! directory or host name can never write to the terminal.

use super::paint::Paint;
use super::style::Style;
use alloc::vec::Vec;

/// What the host knows of the machine's measured boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attest {
    /// The host cannot tell; nothing is shown.
    Unknown,
    /// The boot was measured and verified.
    Verified,
    /// The boot was measured and did not verify, or was not measured.
    Unverified,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    pub user: Vec<u8>,
    pub host: Vec<u8>,
    /// The working directory as shown, `~` already put for home.
    pub cwd: Vec<u8>,
    pub root: bool,
    /// The last command's exit status.
    pub status: i32,
    pub attest: Attest,
    pub jobs: u32,
}

impl Default for Prompt {
    fn default() -> Self {
        Prompt {
            user: Vec::new(),
            host: Vec::new(),
            cwd: Vec::new(),
            root: false,
            status: 0,
            attest: Attest::Unknown,
            jobs: 0,
        }
    }
}

/// Cells the second line's lead takes, and every continuation line's.
pub const LEAD: usize = 4;
/// The fewest cells of the directory kept when the line is too long.
const CWD_MIN: usize = 12;

fn width(p: &Paint<'_>, s: &[u8]) -> usize {
    p.text_width(s)
}

fn number(n: u64) -> Vec<u8> {
    let mut buf = [0u8; 20];
    let len = crate::util::format_u64(n, &mut buf);
    buf[..len].to_vec()
}

impl Prompt {
    /// The first line's parts after the directory, in order.
    fn extras(&self, utf8: bool) -> Vec<(Vec<u8>, Style)> {
        let mut out = Vec::new();
        match (self.attest, utf8) {
            (Attest::Verified, true) => out.push(("✓ attested".as_bytes().to_vec(), Style::Brand)),
            (Attest::Verified, false) => out.push((b"ok attested".to_vec(), Style::Brand)),
            (Attest::Unverified, true) => {
                out.push(("✗ not attested".as_bytes().to_vec(), Style::Bad))
            }
            (Attest::Unverified, false) => out.push((b"NOT attested".to_vec(), Style::Bad)),
            (Attest::Unknown, _) => {}
        }
        if self.jobs > 0 {
            let mut t = b"jobs ".to_vec();
            t.extend_from_slice(&number(self.jobs as u64));
            out.push((t, Style::Status));
        }
        if self.status != 0 {
            let mut t = b"exit ".to_vec();
            if self.status < 0 {
                t.push(b'-');
            }
            t.extend_from_slice(&number(self.status.unsigned_abs() as u64));
            out.push((t, Style::Bad));
        }
        out
    }

    /// Draw the first line, clipped to the terminal's width: the directory
    /// gives up its start first, keeping at least `CWD_MIN` cells.
    pub fn first_line(&self, p: &mut Paint<'_>) {
        let utf8 = p.utf8();
        let corner: &[u8] = if utf8 { "╭─ ".as_bytes() } else { b".- " };
        let ellipsis: &[u8] = if utf8 { "…".as_bytes() } else { b"..." };
        let extras = self.extras(utf8);
        let mut ident = self.user.clone();
        if !self.host.is_empty() {
            ident.push(b'@');
            ident.extend_from_slice(&self.host);
        }
        let fixed = width(p, corner)
            + width(p, &ident)
            + extras.iter().map(|(t, _)| 2 + width(p, t)).sum::<usize>()
            + 2;
        let room = p.cols().saturating_sub(fixed).max(CWD_MIN);
        p.clip(corner, Style::Status);
        p.clip(&ident, Style::Identity);
        if self.cwd.is_empty() {
            // A host with no files has no directory to show.
        } else if width(p, &self.cwd) > room {
            let keep = room.saturating_sub(width(p, ellipsis));
            let tail = p.tail_fitting(&self.cwd, keep);
            p.clip(b"  ", Style::Plain);
            p.clip(ellipsis, Style::Cwd);
            p.clip(tail, Style::Cwd);
        } else {
            p.clip(b"  ", Style::Plain);
            p.clip(&self.cwd, Style::Cwd);
        }
        for (t, s) in &extras {
            p.clip(b"  ", Style::Plain);
            p.clip(t, *s);
        }
    }

    /// Draw the second line's lead: `╰─Ø ` (`╰─# ` for root).
    pub fn lead(&self, p: &mut Paint<'_>) {
        let utf8 = p.utf8();
        p.put_str(if utf8 { "╰─".as_bytes() } else { b"'-" }, Style::Status);
        match (self.root, utf8) {
            (true, _) => p.put_str(b"#", Style::Bad),
            (false, true) => p.put_str("Ø".as_bytes(), Style::Brand),
            (false, false) => p.put_str(b"$", Style::Brand),
        }
        p.put_str(b" ", Style::Plain);
    }
}

/// The lead of every line after the first of a command typed over several.
pub fn continuation(p: &mut Paint<'_>) {
    let utf8 = p.utf8();
    p.put_str(if utf8 { "  · ".as_bytes() } else { b"  > " }, Style::Status);
}
