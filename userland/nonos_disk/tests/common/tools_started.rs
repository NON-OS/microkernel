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

//! An install with tools, planned as an installer plans it, not started.
//! Mounted beside `entropy`, `install_target` and `tools_stick`.

use crate::install_target::TestTarget;
use crate::{entropy, tools_stick};
use nonos_disk::{plan_install, BlockSink, Install, NonosImage, StoreImage};

/// The install of what `stick` lists onto `t`, planned and not started.
pub fn started<'a, S: BlockSink>(
    mut t: TestTarget<S>,
    image: &NonosImage<'a>,
    stick: &mut tools_stick::Stick,
) -> Install<'a, TestTarget<S>> {
    let e = entropy::ENTROPY;
    let planned = plan_install(image, StoreImage::empty(), e, &mut t, stick).expect("a plan");
    let bundles = planned.tools.as_ref().map(|t| t.bundles().len());
    assert_eq!(bundles, Some(stick.records().len()), "a plan with every bundle");
    Install::new(planned, t).expect("an install")
}
