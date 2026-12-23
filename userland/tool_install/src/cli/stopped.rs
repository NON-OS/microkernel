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

//! What the command line says of the disk after a write stopped: nothing
//! written when no write was sent, the swap when the disk changed, a
//! failing disk when it lost a sector, else not to boot it.

use nonos_disk::{ToolsError, WriteError};

pub fn stopped_text(e: WriteError, sent: bool) -> &'static str {
    match (e, sent) {
        (WriteError::TargetChanged, false) => "nothing written; check which disk is connected",
        (_, false) => "nothing written",
        (WriteError::TargetChanged, true) => {
            "the install stopped when it saw the change, or the disk does not keep what it is given; do not boot either disk; check which disk is connected, then install again"
        }
        (WriteError::Mismatch { .. } | WriteError::Tools(ToolsError::Mismatch { .. }), true) => {
            "do not boot this disk; if it repeats, the disk is failing: use another"
        }
        (_, true) => "do not boot this disk, install again",
    }
}

#[cfg(test)]
mod tests {
    use super::stopped_text;
    use nonos_disk::{SinkError, ToolsError, WriteError};

    #[test]
    fn each_stop_says_what_the_disk_took() {
        let sink = WriteError::Sink(SinkError(-110));
        assert_eq!(stopped_text(sink, false), "nothing written");
        assert_eq!(stopped_text(WriteError::TargetKept, false), "nothing written");
        assert!(stopped_text(WriteError::TargetChanged, false).contains("nothing written"));
        assert!(stopped_text(WriteError::TargetChanged, true).contains("either disk"));
        assert_eq!(stopped_text(sink, true), "do not boot this disk, install again");
        assert!(stopped_text(WriteError::Mismatch { lba: 2 }, true).contains("failing"));
        let copy = WriteError::Tools(ToolsError::Mismatch { lba: 9 });
        assert!(stopped_text(copy, true).contains("failing"), "a sector of the copy");
    }
}
