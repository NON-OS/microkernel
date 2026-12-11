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
use super::rebuilt::Rebuilt;

#[test]
fn each_answer_reads_back_and_nothing_else_does() {
    for r in [
        Rebuilt::NoAnchor,
        Rebuilt::Unread,
        Rebuilt::Reproduced,
        Rebuilt::NotReproduced,
        Rebuilt::Withdrawn,
    ] {
        assert_eq!(Rebuilt::parse(&[r.byte()]), Some(r));
    }
    for bad in [&[][..], &[5], &[255], &[2, 0], &[0, 0]] {
        assert_eq!(Rebuilt::parse(bad), None, "{bad:?}");
    }
}
