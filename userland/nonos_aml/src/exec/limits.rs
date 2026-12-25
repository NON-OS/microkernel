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

//! The budget one evaluation runs under. Whatever the table asks, an
//! evaluation ends: past any of these it stops with a fault the capsule
//! logs, and the namespace is left as consistent as the last whole step.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecLimits {
    /// Terms evaluated, counted across every call the evaluation makes.
    pub steps: u64,
    /// Method calls nested inside one another.
    pub call_depth: u32,
    /// Bytes of the capsule's stack the evaluation may use, measured from
    /// where it began: what a call nested inside expressions costs varies
    /// several times over, so the depth alone cannot bound the stack.
    pub stack_bytes: usize,
    /// Bytes of strings, buffers and packages made.
    pub alloc: usize,
    /// Milliseconds spent in Sleep, Stall and timed waits, and waiting on
    /// a device a region access reached (`Host::waited_us`).
    pub time_ms: u64,
}

impl ExecLimits {
    /// Firmware's longest evaluations (an embedded controller poll, a
    /// battery read) take thousands of steps and well under a second; these
    /// leave a hundredfold margin and still end a runaway quickly. Calls
    /// may nest 256 deep, past the 200 some firmware reaches, as long as
    /// they stay within 1 MiB of the capsule's 2 MiB stack: a call costs
    /// about 1.3 KiB nested in a Return and 4.4 KiB four terms down
    /// (measured on the host's release build), and what one method may
    /// still nest after the last check is bounded by the parser's depth.
    pub const DEFAULT: ExecLimits = ExecLimits {
        steps: 2_000_000,
        call_depth: 256,
        stack_bytes: 1 << 20,
        alloc: 8 << 20,
        time_ms: 10_000,
    };
}

impl ExecLimits {
    /// A status read, _STA or _PSC: the longest that ends on any committed
    /// machine of the corpus (acpi_replay_proofs, tests/status_budget.rs) is
    /// 9 449 steps and asks for no wait, so a tenth of a million steps is a
    /// tenfold margin; 1.5 s is three embedded controller transactions at
    /// their 500 ms bound, after which the controller counts as stalled and
    /// answers at once. One that loops or sleeps for ever costs this, not
    /// the full budget, each time it is read.
    pub const STATUS: ExecLimits =
        ExecLimits { steps: 100_000, time_ms: 1_500, ..ExecLimits::DEFAULT };

    /// The budget the method named `seg` runs under: STATUS for _STA and
    /// _PSC, for the readings taken again on a timer, a battery's _BST,
    /// _BIX and _BIF, an adapter's _PSR and a zone's _TMP, and for the
    /// questions put to firmware, _OSC and _DSM; DEFAULT for every other.
    /// Of those readings on the committed corpus the longest that ends is a
    /// _BIF that reads its strings a byte at a time, 26 363 steps under
    /// registers that keep it reading, a quarter of the steps. A _PSR
    /// there polls for ever: it costs this each time it is read, not the
    /// full budget, and so would a _TMP read every second on a hot zone. Of
    /// the corpus's _OSC and _DSM, asked with each UUID NONOS sends, the
    /// longest that ends takes 15 174 steps, and a _DSM there polls for
    /// ever.
    pub fn for_method(seg: [u8; 4]) -> ExecLimits {
        match &seg {
            b"_STA" | b"_PSC" | b"_BST" | b"_BIX" | b"_BIF" | b"_PSR" | b"_TMP" | b"_OSC"
            | b"_DSM" => Self::STATUS,
            _ => Self::DEFAULT,
        }
    }
}

impl Default for ExecLimits {
    fn default() -> Self {
        Self::DEFAULT
    }
}
