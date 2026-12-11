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

//! A tested attempt in NEVL: a test run for the sealed tests and one for the
//! those of tester, each with the time it took in the box, and the box run itself
//! with the writes it refused.

use std::io;

use super::body::Body;
use super::mirror::Mirror;
use super::writer::Nevl;

const TEST_RUN: u16 = 0x0201;
const BOX_RUN: u16 = 0x0304;

/// `counts` are the sealed tests passed and failed, then the added ones.
pub fn tested(
    log: &mut Nevl,
    m: &Mirror,
    task: u32,
    boxed: Option<&([u8; 32], String)>,
    counts: [u16; 4],
) -> io::Result<()> {
    let [sealed_passed, sealed_failed, added_passed, added_failed] = counts;
    let ms = |i: usize| m.runs_ms.get(i).map_or(0, |v| u32::try_from(*v).unwrap_or(u32::MAX));
    let run = |passed: u16, failed: u16, ms: u32, sealed: bool, suite: &str| {
        Body::default()
            .u32(task)
            .u32(u32::from(passed))
            .u32(u32::from(failed))
            .u32(0)
            .u32(ms)
            .flag(sealed)
            .text(suite)
            .0
    };
    log.append(TEST_RUN, &run(sealed_passed, sealed_failed, ms(0), true, "sealed"))?;
    if added_passed + added_failed > 0 {
        log.append(TEST_RUN, &run(added_passed, added_failed, ms(1), false, "added"))?;
    }
    let green = sealed_failed + added_failed == 0;
    let (policy, preset) = boxed.map_or(([0; 32], ""), |(h, w)| (*h, w.as_str()));
    let mut body = Body::default().flag(true).i32(i32::from(!green)).u32(m.refused_writes);
    body = (0..8).fold(body, |b, _| b.u32(0));
    log.append(BOX_RUN, &body.bytes(&policy).text(preset).0)
}
