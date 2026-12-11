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

//! execve argv and envp, read out of the guest. A vector is passed whole
//! or refused: E2BIG for one too large, as Linux answers, and EFAULT for
//! one it cannot read. A vector past the entry ceiling is refused, not cut
//! there, so no program starts on arguments it was never given.

mod refused;
mod whole;
