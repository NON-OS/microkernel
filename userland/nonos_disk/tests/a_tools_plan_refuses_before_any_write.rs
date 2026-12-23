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

//! What a plan of the tools partition refuses before any write: a
//! partition too small for the region, a listing that fails, more bundles
//! than a kernel holds records for, and a listing its own checked header
//! does not hold, so a bundle is never sized by a word the kernel did not
//! check (adr/0024, region, "On an installed disk").

#[path = "common/tools_stick.rs"]
mod tools_stick;

use nonos_disk::{Listed, ToolsCopy, ToolsError, ToolsPlan, ToolsSource};
use nonos_toolchain_bundle::BundleError;
use tools_stick::{bundle, stick, Stick, EINVAL};

const EIO: i64 = -5;

/// The partition the copy tests write into: 8 MiB.
const PARTITION: u64 = 8 << 20;

#[test]
fn a_partition_too_small_is_refused_before_any_write() {
    let err = ToolsPlan::read(&mut stick(), 2 << 20).err().expect("refused");
    assert!(matches!(err, ToolsError::TooLarge { have, .. } if have == 2 << 20));
}

#[test]
fn a_copy_into_a_partition_smaller_than_its_plan_is_refused() {
    let plan = ToolsPlan::read(&mut stick(), PARTITION).expect("plan").expect("some");
    let needed = plan.region_len();
    let err = ToolsCopy::new(plan, 2048, 4096).err().expect("refused");
    assert_eq!(err, ToolsError::TooLarge { needed, have: 4096 * 512 });
}

#[test]
fn a_listing_that_fails_installs_no_region() {
    let mut s = stick();
    s.list_fails = Some((1, EIO));
    assert_eq!(ToolsPlan::read(&mut s, PARTITION).err(), Some(ToolsError::List(EIO)));
}

#[test]
fn more_bundles_than_a_kernel_holds_are_refused() {
    let files = (0..65).map(|i| bundle(&format!("b{i:02}"), 10, 1)).collect();
    let mut s = Stick { files, refuse: None, lie: None, list_fails: None };
    assert_eq!(ToolsPlan::read(&mut s, 1 << 30).err(), Some(ToolsError::Count));
}

/// The stick with the first listing changed by `edit`.
struct Edited(Stick, fn(&mut Listed));

impl ToolsSource for Edited {
    fn listed(&mut self, index: u64) -> Result<Option<Listed>, i64> {
        let mut l = self.0.listed(index)?;
        if index == 0 {
            l.as_mut().map(self.1);
        }
        Ok(l)
    }
    fn read(&mut self, index: u64, offset: u64, out: &mut [u8]) -> Result<(), i64> {
        self.0.read(index, offset, out)
    }
}

fn plan_err(edit: fn(&mut Listed)) -> Option<ToolsError> {
    ToolsPlan::read(&mut Edited(stick(), edit), PARTITION).err()
}

#[test]
fn a_listing_its_header_does_not_hold_is_refused() {
    let name = |l: &mut Listed| l.name[..4].copy_from_slice(b"zzzz");
    assert_eq!(plan_err(name), Some(ToolsError::Bundle(0, BundleError::Name)));
    let bad = |l: &mut Listed| l.name[0] = b'!';
    assert_eq!(plan_err(bad), Some(ToolsError::Bundle(0, BundleError::Name)));
    let padded = |l: &mut Listed| l.name[31] = b'x';
    assert_eq!(plan_err(padded), Some(ToolsError::Bundle(0, BundleError::Name)));
    let longer = |l: &mut Listed| l.body_len += 4096;
    assert!(matches!(plan_err(longer), Some(ToolsError::Bundle(0, BundleError::BodyLength(_)))));
    let short = |l: &mut Listed| l.body_len = 64;
    assert_eq!(plan_err(short), Some(ToolsError::Bundle(0, BundleError::BodyLength(64))));
}

#[test]
fn a_read_past_a_body_is_the_kernel_refusal() {
    let mut s = stick();
    let mut out = [0u8; 16];
    let len = s.records()[1].body_len;
    assert_eq!(s.read(1, len - 8, &mut out), Err(EINVAL));
}
